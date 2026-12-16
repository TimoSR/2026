#include <concepts>
#include <iostream>
#include <memory>
#include <string>
#include <utility>

namespace http
{
    class ILogger
    {
    public:
        virtual ~ILogger() = default;
        virtual void log(const std::string& message) const = 0;
    };
}

class ConsoleLogger : public http::ILogger
{
private:
    std::string _name;

public:
    explicit ConsoleLogger(std::string name) : _name(std::move(name))
    {
    }

    void log(const std::string& message) const override
    {
        std::cout << "  [" << _name << "] " << message << "\n";
    }
};

// The singleton: created on first use, lives for the whole program.
const ConsoleLogger& global_logger()
{
    static const ConsoleLogger instance("static logger");
    return instance;
}

namespace http
{
    // 1. unique_ptr (Rust: Box): Test owns its logger, stored on the heap.
    class TestBox
    {
    private:
        std::unique_ptr<ILogger> _logger;

    public:
        explicit TestBox(std::unique_ptr<ILogger> logger) : _logger(std::move(logger))
        {
        }

        std::string hello() const
        {
            std::string message = "Hello";
            _logger->log(message);
            return message;
        }
    };

    // 2. Template (Rust: generic): no heap allocation, logger type fixed at compile time.
    template <typename TLogger>
        requires std::derived_from<TLogger, ILogger>
    class TestGeneric
    {
    private:
        TLogger _logger;

    public:
        explicit TestGeneric(TLogger logger) : _logger(std::move(logger))
        {
        }

        std::string hello() const
        {
            std::string message = "Hello";
            _logger.log(message);
            return message;
        }
    };

    // 3. Reference: borrows a logger owned elsewhere.
    class TestRef
    {
    private:
        const ILogger& _logger;

    public:
        explicit TestRef(const ILogger& logger) : _logger(logger)
        {
        }

        std::string hello() const
        {
            std::string message = "Hello";
            _logger.log(message);
            return message;
        }
    };

    // 4. shared_ptr (Rust: Arc): logger shared between several owners.
    class TestArc
    {
    private:
        std::shared_ptr<ILogger> _logger;

    public:
        explicit TestArc(std::shared_ptr<ILogger> logger) : _logger(std::move(logger))
        {
        }

        std::string hello() const
        {
            std::string message = "Hello";
            _logger->log(message);
            return message;
        }
    };

    // 5. Static: one global logger (singleton), no field in the class.
    class TestStatic
    {
    public:
        std::string hello() const
        {
            std::string message = "Hello";
            global_logger().log(message);
            return message;
        }
    };
}

int main()
{
    // Single owner (unique_ptr): the logger is moved into the object.
    std::cout << "1. unique_ptr (single owner, heap)\n";
    ConsoleLogger console_logger("box logger");
    auto boxed_logger = std::make_unique<ConsoleLogger>(std::move(console_logger));
    http::TestBox boxed(std::move(boxed_logger));
    boxed.hello();

    // Single owner (template): same, without the heap allocation.
    std::cout << "2. Template (single owner, no heap)\n";
    ConsoleLogger generic_logger("generic logger");
    http::TestGeneric generic(std::move(generic_logger));
    generic.hello();

    // Shared (reference): both objects borrow the same logger.
    std::cout << "3. Reference (shared by borrowing)\n";
    ConsoleLogger borrowed_logger("borrowed logger");
    http::TestRef first_ref(borrowed_logger);
    http::TestRef second_ref(borrowed_logger);
    first_ref.hello();
    second_ref.hello();

    // Shared (shared_ptr): both objects hold a pointer to the same logger.
    std::cout << "4. shared_ptr (shared by reference counting)\n";
    std::shared_ptr<http::ILogger> shared_logger = std::make_shared<ConsoleLogger>("arc logger");
    std::cout << "  owners before: " << shared_logger.use_count() << "\n";
    http::TestArc first_arc(shared_logger);
    http::TestArc second_arc(shared_logger);
    std::cout << "  owners after:  " << shared_logger.use_count() << "\n";
    first_arc.hello();
    second_arc.hello();

    // Shared (static): every object uses the one global logger.
    std::cout << "5. Static (singleton)\n";
    http::TestStatic first_static;
    http::TestStatic second_static;
    first_static.hello();
    second_static.hello();

    return 0;
}
