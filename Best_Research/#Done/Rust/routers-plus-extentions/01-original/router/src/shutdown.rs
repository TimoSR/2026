use std::sync::atomic::{AtomicBool, Ordering};

static SHUTDOWN_REQUESTED: AtomicBool = AtomicBool::new(false);
static HANDLER_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) fn reset()
{
    SHUTDOWN_REQUESTED.store(false, Ordering::SeqCst);
}

pub(crate) fn is_requested() -> bool
{
    return SHUTDOWN_REQUESTED.load(Ordering::SeqCst);
}

pub(crate) fn install_ctrl_c_handler()
{
    if HANDLER_INSTALLED.swap(true, Ordering::SeqCst)
    {
        return;
    }

    install_platform_handler();
}

#[cfg(windows)]
fn install_platform_handler()
{
    const CTRL_C_EVENT: u32 = 0;
    const CTRL_BREAK_EVENT: u32 = 1;

    #[link(name = "kernel32")]
    unsafe extern "system"
    {
        fn SetConsoleCtrlHandler(
            handler: Option<unsafe extern "system" fn(u32) -> i32>,
            add: i32,
        ) -> i32;
    }

    unsafe extern "system" fn handle_console_event(event: u32) -> i32
    {
        if event == CTRL_C_EVENT || event == CTRL_BREAK_EVENT
        {
            SHUTDOWN_REQUESTED.store(true, Ordering::SeqCst);
            return 1;
        }
        return 0;
    }

    // SAFETY: `handle_console_event` is an `extern "system"` callback that only
    // writes to an atomic flag and returns a status integer.
    unsafe
    {
        SetConsoleCtrlHandler(Some(handle_console_event), 1);
    }
}

#[cfg(unix)]
fn install_platform_handler()
{
    const SIGINT: i32 = 2;

    unsafe extern "C"
    {
        fn signal(sig: i32, handler: unsafe extern "C" fn(i32)) -> usize;
    }

    unsafe extern "C" fn handle_sigint(_sig: i32)
    {
        SHUTDOWN_REQUESTED.store(true, Ordering::SeqCst);
    }

    // SAFETY: `handle_sigint` only performs an atomic store, which is async-signal-safe.
    unsafe
    {
        signal(SIGINT, handle_sigint);
    }
}

#[cfg(not(any(windows, unix)))]
fn install_platform_handler()
{
}
