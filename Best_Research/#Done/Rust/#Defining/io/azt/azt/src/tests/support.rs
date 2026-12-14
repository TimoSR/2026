//! What the test files share.

/// Runs an output block and gives back what it printed, so that a test can
/// compare it with the text it expects.
///
/// `let printed_text = printed! { << distance = {distance} meters. };`
macro_rules! printed
{
    ($($lines:tt)*) =>
    {{
        let mut text: Vec<u8> = Vec::new();

        azt::output::to! {
            writer: &mut text,
            $($lines)*
        }

        $crate::tests::support::text_of(&text)
    }};
}

pub(crate) use printed;

/// The bytes a writer received, as text.
pub(crate) fn text_of(bytes: &[u8]) -> String
{
    return String::from_utf8_lossy(bytes).into_owned();
}

/// How often `part` occurs in `text`.
pub(crate) fn count_of(text: &str, part: &str) -> usize
{
    let mut count = 0;
    let mut rest = text;

    while let Some(position) = rest.find(part)
    {
        count += 1;
        rest = &rest[position + part.len()..];
    }

    return count;
}
