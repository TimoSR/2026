use std::sync::Arc;
use std::sync::LazyLock;

mod http {
    use std::sync::Arc;

    pub trait ILogger {
        fn log(&self, message: &str);
    }

    // 1. Box: Test owns its logger, stored on the heap.
    pub struct TestBox {
        logger: Box<dyn ILogger>,
    }

    impl TestBox {
        pub fn new(logger: Box<dyn ILogger>) -> TestBox {
            return TestBox { logger };
        }

        pub fn hello(&self) -> String {
            let message = String::from("Hello");
            self.logger.log(&message);
            return message;
        }
    }

    // 2. Generic: no heap allocation, logger type fixed at compile time.
    pub struct TestGeneric<TLogger>
    where
        TLogger: ILogger,
    {
        logger: TLogger,
    }

    impl<TLogger> TestGeneric<TLogger>
    where
        TLogger: ILogger,
    {
        pub fn new(logger: TLogger) -> TestGeneric<TLogger> {
            return TestGeneric { logger };
        }

        pub fn hello(&self) -> String {
            let message = String::from("Hello");
            self.logger.log(&message);
            return message;
        }
    }

    // 3. Reference: borrows a logger owned elsewhere.
    pub struct TestRef<'logger> {
        logger: &'logger dyn ILogger,
    }

    impl<'logger> TestRef<'logger> {
        pub fn new(logger: &'logger dyn ILogger) -> TestRef<'logger> {
            return TestRef { logger };
        }

        pub fn hello(&self) -> String {
            let message = String::from("Hello");
            self.logger.log(&message);
            return message;
        }
    }

    // 4. Arc: logger shared between several owners.
    pub struct TestArc {
        logger: Arc<dyn ILogger>,
    }

    impl TestArc {
        pub fn new(logger: Arc<dyn ILogger>) -> TestArc {
            return TestArc { logger };
        }

        pub fn hello(&self) -> String {
            let message = String::from("Hello");
            self.logger.log(&message);
            return message;
        }
    }

    // 5. Static: one global logger (singleton), no field in the struct.
    pub struct TestStatic;

    impl TestStatic {
        pub fn new() -> TestStatic {
            return TestStatic;
        }

        pub fn hello(&self) -> String {
            let message = String::from("Hello");
            super::LOGGER.log(&message);
            return message;
        }
    }

    // 6. SharedLogger: same sharing as Arc, but the Arc is hidden inside a handle.

    /// A cheap-to-clone handle to one shared logger.
    /// The Arc is private, so callers never see it.
    #[derive(Clone)]
    pub struct SharedLogger {
        // Send + Sync: a library can't know whether callers use threads,
        // so the handle only accepts thread-safe loggers.
        inner: Arc<dyn ILogger + Send + Sync>,
    }

    impl SharedLogger {
        pub fn new(logger: impl ILogger + Send + Sync + 'static) -> SharedLogger {
            return SharedLogger {
                inner: Arc::new(logger),
            };
        }

        pub fn log(&self, message: &str) {
            self.inner.log(message);
        }

        /// How many handles currently point at the logger.
        pub fn owners(&self) -> usize {
            return Arc::strong_count(&self.inner);
        }
    }

    pub struct TestShared {
        logger: SharedLogger,
    }

    impl TestShared {
        pub fn new(logger: SharedLogger) -> TestShared {
            return TestShared { logger };
        }

        pub fn hello(&self) -> String {
            let message = String::from("Hello");
            self.logger.log(&message);
            return message;
        }
    }
}

// The singleton: created on first use, lives for the whole program.
static LOGGER: LazyLock<ConsoleLogger> = LazyLock::new(|| ConsoleLogger::new("static logger"));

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

impl http::ILogger for ConsoleLogger {
    fn log(&self, message: &str) {
        println!("  [{}] {}", self.name, message);
    }
}

fn main() {
    // Single owner (Box): the logger is moved into the object.
    println!("1. Box (single owner, heap)");
    let console_logger = ConsoleLogger::new("box logger");
    let boxed_logger = Box::new(console_logger);
    let boxed = http::TestBox::new(boxed_logger);
    boxed.hello();

    // Single owner (generic): same, without the heap allocation.
    println!("2. Generic (single owner, no heap)");
    let generic_logger = ConsoleLogger::new("generic logger");
    let generic = http::TestGeneric::new(generic_logger);
    generic.hello();

    // Shared (reference): both objects borrow the same logger.
    println!("3. Reference (shared by borrowing)");
    let borrowed_logger = ConsoleLogger::new("borrowed logger");
    let first_ref = http::TestRef::new(&borrowed_logger);
    let second_ref = http::TestRef::new(&borrowed_logger);
    first_ref.hello();
    second_ref.hello();

    // Shared (Arc): both objects hold a pointer to the same logger.
    println!("4. Arc (shared by reference counting)");
    let shared_logger: Arc<dyn http::ILogger> = Arc::new(ConsoleLogger::new("arc logger"));
    println!("  owners before: {}", Arc::strong_count(&shared_logger));
    let first_arc = http::TestArc::new(Arc::clone(&shared_logger));
    let second_arc = http::TestArc::new(Arc::clone(&shared_logger));
    println!("  owners after:  {}", Arc::strong_count(&shared_logger));
    first_arc.hello();
    second_arc.hello();

    // Shared (static): every object uses the one global logger.
    println!("5. Static (singleton)");
    let first_static = http::TestStatic::new();
    let second_static = http::TestStatic::new();
    first_static.hello();
    second_static.hello();

    // Shared (SharedLogger): like Arc, but the caller never touches the Arc.
    println!("6. SharedLogger (Arc hidden behind a handle)");
    let handle_logger = ConsoleLogger::new("shared logger");
    let logger_handle = http::SharedLogger::new(handle_logger);
    println!("  owners before: {}", logger_handle.owners());
    let first_shared = http::TestShared::new(logger_handle.clone());
    let second_shared = http::TestShared::new(logger_handle.clone());
    println!("  owners after:  {}", logger_handle.owners());
    first_shared.hello();
    second_shared.hello();
}