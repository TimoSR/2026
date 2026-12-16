use std::cell::UnsafeCell;
use std::ops::{Deref, DerefMut};
use std::ptr::NonNull;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;

// ---------------------------------------------------------------------------
// 1. A hand-written Arc: raw pointers, manual reference counting, manual free.
// ---------------------------------------------------------------------------

struct ArcInner<TValue> {
    owners: AtomicUsize,
    value: TValue,
}

pub struct MyArc<TValue> {
    pointer: NonNull<ArcInner<TValue>>,
}

// SAFETY: MyArc hands out &TValue to every thread that holds a clone, and the
// last clone (on any thread) drops the value. That is sound only if TValue is
// both Send and Sync. The compiler cannot work this out for a raw pointer.
unsafe impl<TValue> Send for MyArc<TValue> where TValue: Send + Sync {}
unsafe impl<TValue> Sync for MyArc<TValue> where TValue: Send + Sync {}

impl<TValue> MyArc<TValue> {
    pub fn new(value: TValue) -> MyArc<TValue> {
        let inner = Box::new(ArcInner {
            owners: AtomicUsize::new(1),
            value,
        });
        // Give up Box's ownership; from here on we free the memory ourselves.
        let pointer = NonNull::from(Box::leak(inner));
        return MyArc { pointer };
    }

    pub fn owners(&self) -> usize {
        return self.inner().owners.load(Ordering::Acquire);
    }

    fn inner(&self) -> &ArcInner<TValue> {
        // SAFETY: the allocation lives until the last MyArc is dropped, and
        // `self` is a MyArc, so it has not been freed yet.
        return unsafe { self.pointer.as_ref() };
    }
}

impl<TValue> Clone for MyArc<TValue> {
    fn clone(&self) -> MyArc<TValue> {
        // Relaxed is enough: we already hold a reference, so the count cannot
        // reach zero while we add to it.
        self.inner().owners.fetch_add(1, Ordering::Relaxed);
        return MyArc {
            pointer: self.pointer,
        };
    }
}

impl<TValue> Deref for MyArc<TValue> {
    type Target = TValue;

    fn deref(&self) -> &TValue {
        return &self.inner().value;
    }
}

impl<TValue> Drop for MyArc<TValue> {
    fn drop(&mut self) {
        // fetch_sub returns the previous count: 1 means we were the last owner.
        if self.inner().owners.fetch_sub(1, Ordering::Release) != 1 {
            return;
        }
        // Make sure we see everything other threads did before they released.
        std::sync::atomic::fence(Ordering::Acquire);
        // SAFETY: the count hit zero, so no other MyArc points here any more.
        // The pointer came from a Box, so turning it back into a Box frees it.
        unsafe {
            drop(Box::from_raw(self.pointer.as_ptr()));
        }
    }
}

// ---------------------------------------------------------------------------
// 2. A hand-written mutex (spin lock): UnsafeCell gives mutation through &self.
// ---------------------------------------------------------------------------

pub struct SpinLock<TValue> {
    locked: AtomicBool,
    value: UnsafeCell<TValue>,
}

// SAFETY: the lock guarantees only one thread touches `value` at a time, so
// sharing &SpinLock between threads is fine as long as TValue can be sent.
unsafe impl<TValue> Sync for SpinLock<TValue> where TValue: Send {}

pub struct SpinGuard<'lock, TValue> {
    lock: &'lock SpinLock<TValue>,
}

// SAFETY: sharing &SpinGuard between threads gives each of them a &TValue
// through Deref, so TValue has to be Sync. Writing this impl by hand also
// replaces the automatic one, which would only ask for TValue: Send and so
// would let two threads read a SpinGuard<Cell<i32>> at the same time.
unsafe impl<'lock, TValue> Sync for SpinGuard<'lock, TValue> where TValue: Sync {}

impl<TValue> SpinLock<TValue> {
    pub fn new(value: TValue) -> SpinLock<TValue> {
        return SpinLock {
            locked: AtomicBool::new(false),
            value: UnsafeCell::new(value),
        };
    }

    pub fn lock<'lock>(&'lock self) -> SpinGuard<'lock, TValue> {
        while self
            .locked
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            std::hint::spin_loop();
        }
        return SpinGuard { lock: self };
    }
}

impl<'lock, TValue> Deref for SpinGuard<'lock, TValue> {
    type Target = TValue;

    fn deref(&self) -> &TValue {
        // SAFETY: a SpinGuard exists only while the lock is held.
        return unsafe { &*self.lock.value.get() };
    }
}

impl<'lock, TValue> DerefMut for SpinGuard<'lock, TValue> {
    fn deref_mut(&mut self) -> &mut TValue {
        // SAFETY: the lock is held and `&mut self` means this guard is not
        // lending the value out anywhere else, so the &mut is unique.
        return unsafe { &mut *self.lock.value.get() };
    }
}

impl<'lock, TValue> Drop for SpinGuard<'lock, TValue> {
    fn drop(&mut self) {
        self.lock.locked.store(false, Ordering::Release);
    }
}

// ---------------------------------------------------------------------------
// 3. A hand-written `Box<dyn ILogger>`: type erasure with a manual vtable.
// ---------------------------------------------------------------------------

pub trait ILogger {
    fn log(&self, message: &str);
}

struct LoggerVTable {
    log: unsafe fn(*const (), &str),
    destroy: unsafe fn(*mut ()),
}

pub struct RawLogger {
    data: *mut (),
    vtable: &'static LoggerVTable,
}

/// # Safety
/// `data` must point to a live TLogger.
unsafe fn log_erased<TLogger>(data: *const (), message: &str)
where
    TLogger: ILogger,
{
    // SAFETY: guaranteed by the caller.
    let logger = unsafe { &*(data as *const TLogger) };
    logger.log(message);
}

/// # Safety
/// `data` must come from Box::<TLogger>::into_raw and must not be used again.
unsafe fn destroy_erased<TLogger>(data: *mut ()) {
    // SAFETY: guaranteed by the caller.
    unsafe {
        drop(Box::from_raw(data as *mut TLogger));
    }
}

impl RawLogger {
    pub fn new<TLogger>(logger: TLogger) -> RawLogger
    where
        TLogger: ILogger + 'static,
    {
        let data = Box::into_raw(Box::new(logger)) as *mut ();
        // One vtable per concrete type, built at compile time.
        let vtable: &'static LoggerVTable = &LoggerVTable {
            log: log_erased::<TLogger>,
            destroy: destroy_erased::<TLogger>,
        };
        return RawLogger { data, vtable };
    }

    pub fn log(&self, message: &str) {
        // SAFETY: `data` and `vtable` were created together in `new` for the
        // same TLogger, and `data` is alive until RawLogger is dropped.
        unsafe {
            (self.vtable.log)(self.data, message);
        }
    }
}

impl Drop for RawLogger {
    fn drop(&mut self) {
        // SAFETY: `data` came from Box::into_raw in `new` and is never used
        // after this point.
        unsafe {
            (self.vtable.destroy)(self.data);
        }
    }
}

// ---------------------------------------------------------------------------

struct ConsoleLogger {
    name: String,
}

impl ConsoleLogger {
    pub fn new(name: &str) -> ConsoleLogger {
        return ConsoleLogger {
            name: String::from(name),
        };
    }
}

impl ILogger for ConsoleLogger {
    fn log(&self, message: &str) {
        println!("  [{}] {}", self.name, message);
    }
}

impl Drop for ConsoleLogger {
    fn drop(&mut self) {
        println!("  [{}] dropped", self.name);
    }
}

fn main() {
    println!("1 + 2. MyArc<SpinLock<u64>> shared by four threads");
    let counter = MyArc::new(SpinLock::new(0u64));
    let mut handles = Vec::new();
    for _ in 0..4 {
        let counter_for_thread = counter.clone();
        handles.push(thread::spawn(move || {
            for _ in 0..10_000 {
                *counter_for_thread.lock() += 1;
            }
        }));
    }
    for handle in handles {
        // join only fails if the thread panicked; report it instead of
        // panicking here as well.
        if handle.join().is_err() {
            eprintln!("  a counter thread panicked, so the counter below is short");
        }
    }
    println!("  owners after join: {}", counter.owners());
    println!("  counter:           {}", *counter.lock());

    println!("3. RawLogger (manual vtable)");
    let raw_logger = RawLogger::new(ConsoleLogger::new("raw logger"));
    raw_logger.log("Hello");
    drop(raw_logger);
    println!("done");
}
