//! Which variables an input block declares and assigns, and in which order
//! it asks for them.
//!
//! `azt::input!` reads from the console, which a test cannot type into. The
//! tests therefore use `azt::input::from!`, the same macro with the reader and
//! the writer named.

use crate::tests::support;

/// An input block declares its variables, and they still exist after the
/// block. Each one shows its own name as the prompt.
#[test]
fn a_block_declares_the_variables_it_reads()
{
    let mut typed_lines: &[u8] = b"12.5\n2.5\n";
    let mut console: Vec<u8> = Vec::new();

    azt::input::from! {
        reader: &mut typed_lines,
        writer: &mut console,
        let distance: f64,
        let time: f64,
    }

    assert_eq!(distance, 12.5);
    assert_eq!(time, 2.5);
    assert_eq!(support::text_of(&console), "distance = time = ");
}

/// A variable that exists already is assigned by naming it, without `let`.
#[test]
fn name_a_variable_that_exists_already_to_assign_it()
{
    let mut typed_lines: &[u8] = b"12.5\nTimothy\n";
    let mut console: Vec<u8> = Vec::new();

    let distance: f64;
    let name: String;

    azt::input::from! {
        reader: &mut typed_lines,
        writer: &mut console,
        distance,
        name,
    }

    assert_eq!(distance, 12.5);
    assert_eq!(name, "Timothy");
    assert_eq!(support::text_of(&console), "distance = name = ");
}

/// `let mut` declares a variable that can be changed afterwards.
#[test]
fn use_let_mut_for_a_variable_that_changes_later()
{
    let mut typed_lines: &[u8] = b"4.0\n";
    let mut console: Vec<u8> = Vec::new();

    azt::input::from! {
        reader: &mut typed_lines,
        writer: &mut console,
        let mut mass: f64,
    }

    mass += 1.0;

    assert_eq!(mass, 5.0);
}

/// The type may be left out when it follows from how the variable is used.
#[test]
fn the_type_may_follow_from_later_use()
{
    let mut typed_lines: &[u8] = b"12.5\n4.0\n";
    let mut console: Vec<u8> = Vec::new();

    azt::input::from! {
        reader: &mut typed_lines,
        writer: &mut console,
        let distance,
        let mut mass,
    }

    // These two lines are what tells the compiler that both variables are `f64`.
    let distance_in_meters: f64 = distance;
    let mass_before_the_change: f64 = mass;

    mass += 1.0;

    assert_eq!(distance_in_meters, 12.5);
    assert_eq!(mass_before_the_change, 4.0);
    assert_eq!(mass, 5.0);
    assert_eq!(support::text_of(&console), "distance = mass = ");
}

/// `name: Type` without `let` declares the variable as well.
#[test]
fn a_name_with_a_type_declares_the_variable_too()
{
    let mut typed_lines: &[u8] = b"4.0\n";
    let mut console: Vec<u8> = Vec::new();

    azt::input::from! {
        reader: &mut typed_lines,
        writer: &mut console,
        mass: f64,
    }

    assert_eq!(mass, 4.0);
}

/// The kinds of items can be mixed in one block, in any order. The values are
/// asked for in the order of the items.
#[test]
fn every_kind_of_item_can_be_mixed_in_one_block()
{
    let mut typed_lines: &[u8] = b"2.5\n12.5\n4.0\n1.0\nTimothy\n";
    let mut console: Vec<u8> = Vec::new();

    let time: f64;
    let name: String;

    azt::input::from! {
        reader: &mut typed_lines,
        writer: &mut console,
        time,
        let distance: f64,
        mass: f64,
        let mut bonus_mass: f64,
        name,
    }

    bonus_mass += mass;

    assert_eq!(time, 2.5);
    assert_eq!(distance, 12.5);
    assert_eq!(mass, 4.0);
    assert_eq!(bonus_mass, 5.0);
    assert_eq!(name, "Timothy");
    assert_eq!(
        support::text_of(&console),
        "time = distance = mass = bonus_mass = name = "
    );
}

/// The comma behind the last item is optional.
#[test]
fn the_last_comma_is_optional()
{
    let mut typed_lines: &[u8] = b"12.5\n2.5\n";
    let mut console: Vec<u8> = Vec::new();

    azt::input::from! {
        reader: &mut typed_lines,
        writer: &mut console,
        let distance: f64,
        let time: f64
    }

    assert_eq!(distance, 12.5);
    assert_eq!(time, 2.5);
}

/// A line that is not a valid value is reported and asked for again, before
/// the block moves on to its next item.
#[test]
fn an_item_is_asked_for_again_until_its_line_is_valid()
{
    let mut typed_lines: &[u8] = b"far\n12.5\n2.5\n";
    let mut console: Vec<u8> = Vec::new();

    azt::input::from! {
        reader: &mut typed_lines,
        writer: &mut console,
        let distance: f64,
        let time: f64,
    }

    assert_eq!(distance, 12.5);
    assert_eq!(time, 2.5);

    let console_text = support::text_of(&console);
    assert_eq!(support::count_of(&console_text, "distance = "), 2);
    assert_eq!(support::count_of(&console_text, "Invalid distance: "), 1);
    assert_eq!(support::count_of(&console_text, "time = "), 1);
}

/// When the input ends early, the block does not fail: each remaining
/// variable gets the default value of its type, and a warning says so.
#[test]
fn the_remaining_variables_get_default_values_when_the_input_ends_early()
{
    let mut typed_lines: &[u8] = b"12.5\n";
    let mut console: Vec<u8> = Vec::new();

    azt::input::from! {
        reader: &mut typed_lines,
        writer: &mut console,
        let distance: f64,
        let time: f64,
        let name: String,
    }

    assert_eq!(distance, 12.5);
    assert_eq!(time, 0.0);
    assert_eq!(name, "");

    let console_text = support::text_of(&console);
    let time_warning = "Warning: end of input while reading time. Using default value for time.\n";
    let name_warning = "Warning: end of input while reading name. Using default value for name.\n";

    assert_eq!(support::count_of(&console_text, time_warning), 1);
    assert_eq!(support::count_of(&console_text, name_warning), 1);
}
