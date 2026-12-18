//! How a k6 cross-check is configured from the command line.
//!
//! `cargo run --release -- k6` runs every scenario once; `cargo run --release -- k6 3` runs the
//! whole list three times so the report can show medians.

use crate::k6_bench::comparison;

/// Without arguments the comparison runs one round, the same as `K6ComparisonOptions::default()`.
#[test]
fn run_one_round_by_default() -> Result<(), String>
{
    let no_arguments: [String; 0] = [];

    let options = comparison::K6ComparisonOptions::from_arguments(&no_arguments)?;

    assert_eq!(options.rounds, 1);
    assert_eq!(comparison::K6ComparisonOptions::default().rounds, 1);
    return Ok(());
}

/// The first argument after `k6` is the number of rounds.
#[test]
fn ask_for_three_rounds() -> Result<(), String>
{
    let arguments = [String::from("3")];

    let options = comparison::K6ComparisonOptions::from_arguments(&arguments)?;

    assert_eq!(options.rounds, 3);
    return Ok(());
}

/// Matrix: round counts that are refused. A mistyped count stops the run with a message instead
/// of quietly running a single round.
#[test]
fn matrix_refused_round_counts()
{
    struct RefusedCase
    {
        scenario: &'static str,
        rounds_text: &'static str,
    }

    #[rustfmt::skip]
    let matrix = [
        RefusedCase { scenario: "zero rounds",       rounds_text: "0" },
        RefusedCase { scenario: "negative",          rounds_text: "-1" },
        RefusedCase { scenario: "fraction",          rounds_text: "2.5" },
        RefusedCase { scenario: "number with unit",  rounds_text: "3x" },
        RefusedCase { scenario: "word",              rounds_text: "three" },
        RefusedCase { scenario: "empty text",        rounds_text: "" },
    ];

    for case in matrix
    {
        let arguments = [String::from(case.rounds_text)];
        match comparison::K6ComparisonOptions::from_arguments(&arguments)
        {
            Ok(options) => panic!("{}: accepted as {} rounds", case.scenario, options.rounds),
            Err(reason) => assert!(
                reason.contains("is not a number of rounds"),
                "{}: {reason}",
                case.scenario
            ),
        }
    }
}
