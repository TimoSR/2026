pub(crate) mod block_writer;
pub(crate) mod output_value;

/// Prints lines of text with values in them to a writer of the caller's choice.
///
/// The same as [`azt::output!`](crate::output!), with the destination named
/// first. Anything that implements `std::io::Write` works: a file, a network
/// connection, or a `Vec<u8>` in a test.
///
/// ```
/// let distance = 12.5;
/// let mut text: Vec<u8> = Vec::new();
///
/// azt::output::to! {
///     writer: &mut text,
///     << distance = {distance} meters.
/// }
///
/// assert_eq!(text, b"distance = 12.5 meters.\n");
/// ```
///
/// The writer receives each block in a single write.
pub use azt_macros::output_to as to;
