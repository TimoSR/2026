use std::fmt::Display;
use std::io::Write;

/// The contract of a value that can appear between `{` and `}` in an output line.
///
/// It is implemented for everything that implements `Display`, and for arrays,
/// slices and vectors of such values, which print as `[first, second, third]`.
/// To make a type of your own printable, implement `Display` for it.
///
/// The generated code calls the method as `(&(value)).write_output_value(...)`.
/// The compiler then picks the implementation that fits the type of the value,
/// which is what lets a list and a single value be written the same way in an
/// output line.
pub trait IOutputValueContract
{
    /// Appends what the value prints as to `block`.
    fn write_output_value(self, block: &mut Vec<u8>);
}

/// Anything with a `Display` implementation: numbers, text, and the caller's own types.
impl<Displayed> IOutputValueContract for &&Displayed
where
    Displayed: Display + ?Sized,
{
    fn write_output_value(self, block: &mut Vec<u8>)
    {
        append_displayed(block, *self);
    }
}

// Macro suggestion: the three list implementations below differ only in the
// type they are written for, so a declarative macro could generate them from
// a list of types.

impl<Item> IOutputValueContract for &[Item]
where
    Item: Display,
{
    fn write_output_value(self, block: &mut Vec<u8>)
    {
        append_list(block, self);
    }
}

impl<Item, const ITEM_COUNT: usize> IOutputValueContract for &[Item; ITEM_COUNT]
where
    Item: Display,
{
    fn write_output_value(self, block: &mut Vec<u8>)
    {
        append_list(block, self.as_slice());
    }
}

impl<Item> IOutputValueContract for &Vec<Item>
where
    Item: Display,
{
    fn write_output_value(self, block: &mut Vec<u8>)
    {
        append_list(block, self.as_slice());
    }
}

fn append_displayed<Displayed>(block: &mut Vec<u8>, value: &Displayed)
where
    Displayed: Display + ?Sized,
{
    // Appending to a `Vec<u8>` cannot fail. The one error that is left is a
    // `Display` implementation that reports one itself. What it printed up to
    // that point stays in the block, and the rest of the block is still printed.
    let _display_outcome = write!(block, "{}", value);
}

/// Appends `[first, second, third]`.
fn append_list<Item>(block: &mut Vec<u8>, items: &[Item])
where
    Item: Display,
{
    block.push(b'[');

    let mut index = 0;

    while index < items.len()
    {
        if index > 0
        {
            block.extend_from_slice(b", ");
        }

        append_displayed(block, &items[index]);
        index += 1;
    }

    block.push(b']');
}
