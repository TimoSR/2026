//! The macros `azt::input!` and `azt::input::from!`.
//!
//! An input block is a list of items, one per value to read:
//!
//! ```text
//! azt::input! {
//!     let distance: f64,
//!     time,
//!     let mut mass: f64,
//! }
//! ```
//!
//! The macros work in two steps, each done by a helper macro that walks the
//! list item by item:
//!
//! 1. `__input_declare!` declares a variable for every item that asks for one.
//! 2. `__input_read!` reads one value per item and assigns it, through
//!    `__input_assign!`.
//!
//! Step 1 happens in the caller's own scope, so the variables still exist
//! after the block.

// Macro suggestion: the two helpers recognise the same six item shapes. A
// procedural macro could read the list once and write the declarations and
// the reads together.

/// Reads typed values from the console, one line per value.
///
/// Each item shows the prompt `name = ` and waits for a line. A line that is
/// not a valid value is reported and asked for again.
///
/// ```no_run
/// let time: f64;
///
/// azt::input! {
///     let distance: f64,
///     time,
///     let mut mass: f64,
/// }
///
/// mass += 1.0;
/// ```
///
/// An item is one of:
///
/// | Item | Meaning |
/// |---|---|
/// | `name` | assigns to a variable that exists already |
/// | `let name: Type` | declares the variable |
/// | `let mut name: Type` | declares it as changeable |
/// | `let name`, `let mut name` | declares it; the type follows from how the variable is used |
/// | `name: Type` | the same as `let name: Type` |
///
/// When the input ends or the console fails, a warning is shown and the
/// variable gets the default value of its type. To handle that case yourself,
/// call [`azt::input::try_read_value_from`](crate::input::try_read_value_from).
///
/// To read from something other than the console, use [`azt::input::from!`](crate::input::from).
#[macro_export]
macro_rules! input
{
    ($($items:tt)+) =>
    {
        $crate::__input_declare! { $($items)+ }

        {
            let __input_console = ::std::io::stdin();
            let mut __input_reader = __input_console.lock();

            let __prompt_console = ::std::io::stdout();
            let mut __prompt_writer = __prompt_console.lock();

            $crate::__input_read! { (&mut __input_reader, &mut __prompt_writer) $($items)+ }
        }
    };
}

/// Reads typed values from a reader of the caller's choice.
///
/// The same as [`azt::input!`](crate::input!), with the source of the lines
/// and the destination of the prompts named first. This is the form to use in
/// a test.
///
/// ```
/// let mut typed_lines: &[u8] = b"12.5\n2.5\n";
/// let mut console: Vec<u8> = Vec::new();
///
/// azt::input::from! {
///     reader: &mut typed_lines,
///     writer: &mut console,
///     let distance: f64,
///     let time: f64,
/// }
///
/// assert_eq!(distance / time, 5.0);
/// assert_eq!(console, b"distance = time = ");
/// ```
#[doc(hidden)]
#[macro_export]
macro_rules! input_from
{
    (reader: $reader:expr, writer: $writer:expr, $($items:tt)+) =>
    {
        $crate::__input_declare! { $($items)+ }

        {
            let mut __input_reader = $reader;
            let mut __prompt_writer = $writer;

            $crate::__input_read! { (&mut __input_reader, &mut __prompt_writer) $($items)+ }
        }
    };
}

/// Step 1: declares a variable for every item that asks for one.
///
/// Each rule handles the first item of the list and passes the rest on.
#[doc(hidden)]
#[macro_export]
macro_rules! __input_declare
{
    // The end of the list.
    () => {};

    // let mut name: Type
    (let mut $name:ident : $value_type:ty $(, $($rest:tt)*)?) =>
    {
        let mut $name: $value_type;
        $crate::__input_declare! { $($($rest)*)? }
    };

    // let mut name
    (let mut $name:ident $(, $($rest:tt)*)?) =>
    {
        let mut $name;
        $crate::__input_declare! { $($($rest)*)? }
    };

    // let name: Type
    (let $name:ident : $value_type:ty $(, $($rest:tt)*)?) =>
    {
        let $name: $value_type;
        $crate::__input_declare! { $($($rest)*)? }
    };

    // let name
    (let $name:ident $(, $($rest:tt)*)?) =>
    {
        let $name;
        $crate::__input_declare! { $($($rest)*)? }
    };

    // A constant is fixed at compile time; input arrives while the program runs.
    (const $($rest:tt)*) =>
    {
        ::std::compile_error!("azt::input! cannot read into a `const`: input arrives while the program runs. Use `let name: Type` or a variable that exists already.");
    };

    // name: Type
    ($name:ident : $value_type:ty $(, $($rest:tt)*)?) =>
    {
        let $name: $value_type;
        $crate::__input_declare! { $($($rest)*)? }
    };

    // name: a variable that exists already, so there is nothing to declare.
    ($name:ident $(, $($rest:tt)*)?) =>
    {
        $crate::__input_declare! { $($($rest)*)? }
    };

    // Anything else.
    ($($unexpected:tt)+) =>
    {
        ::std::compile_error!("azt::input! expects a list of items separated by commas, for example: let distance: f64, time, let mut mass: f64");
    };
}

/// Step 2: reads one value per item and assigns it to the item's variable.
///
/// `$streams` is the pair `(reader, writer)`, passed along as one piece.
#[doc(hidden)]
#[macro_export]
macro_rules! __input_read
{
    // The end of the list.
    ($streams:tt) => {};

    // let mut name: Type
    ($streams:tt let mut $name:ident : $value_type:ty $(, $($rest:tt)*)?) =>
    {
        $crate::__input_assign! { $streams $name: $value_type }
        $crate::__input_read! { $streams $($($rest)*)? }
    };

    // let mut name
    ($streams:tt let mut $name:ident $(, $($rest:tt)*)?) =>
    {
        $crate::__input_assign! { $streams $name }
        $crate::__input_read! { $streams $($($rest)*)? }
    };

    // let name: Type
    ($streams:tt let $name:ident : $value_type:ty $(, $($rest:tt)*)?) =>
    {
        $crate::__input_assign! { $streams $name: $value_type }
        $crate::__input_read! { $streams $($($rest)*)? }
    };

    // let name
    ($streams:tt let $name:ident $(, $($rest:tt)*)?) =>
    {
        $crate::__input_assign! { $streams $name }
        $crate::__input_read! { $streams $($($rest)*)? }
    };

    // const: step 1 has reported it already.
    ($streams:tt const $($rest:tt)*) => {};

    // name: Type
    ($streams:tt $name:ident : $value_type:ty $(, $($rest:tt)*)?) =>
    {
        $crate::__input_assign! { $streams $name: $value_type }
        $crate::__input_read! { $streams $($($rest)*)? }
    };

    // name
    ($streams:tt $name:ident $(, $($rest:tt)*)?) =>
    {
        $crate::__input_assign! { $streams $name }
        $crate::__input_read! { $streams $($($rest)*)? }
    };

    // Anything else: step 1 has reported it already.
    ($streams:tt $($unexpected:tt)+) => {};
}

/// Reads one value and assigns it to the variable `name`.
///
/// The prompt is the name of the variable.
#[doc(hidden)]
#[macro_export]
macro_rules! __input_assign {
    // The type of the value is given.
    (($reader:expr, $writer:expr) $name:ident : $value_type:ty) => {
        $name = $crate::input::read_value_from::<$value_type, _, _>(
            $reader,
            $writer,
            ::std::stringify!($name),
        );
    };

    // The type of the value follows from how the variable is used.
    (($reader:expr, $writer:expr) $name:ident) => {
        $name = $crate::input::read_value_from($reader, $writer, ::std::stringify!($name));
    };
}
