//this file is the module `crate::tricks::tests::describe_tests`
//it is a descendant of `tricks`, so it may use the private items of `tricks`
use crate::tricks;

//the tests use the types through their contract
type IDescribe = dyn tricks::IDescribeContract;

/// A caller holds any describable value through its contract and asks for its description.
#[test]
fn describes_a_value_through_its_contract() {
    let config = tricks::PrinterConfig::new("Office");
    let describable: &IDescribe = &config;

    let description = describable.describe();

    assert_eq!(description, "Office x1");
}

/// A new config starts with the default number of copies, and the caller changes it
/// through the setter because the field itself is private.
#[test]
fn changes_the_copies_through_the_setter() {
    let mut config = tricks::PrinterConfig::new("Office");
    assert_eq!(config.copies(), tricks::PrinterConfig::DEFAULT_COPIES);

    config.set_copies(3);

    assert_eq!(config.copies(), 3);
}

/// Tests are a child module of `tricks`, so they reach what outside callers cannot:
/// the private field `copies` and the private function `parent_label`.
#[test]
fn private_items_are_reachable_from_the_tests_module() {
    let mut config = tricks::PrinterConfig::new("Office");
    config.copies = 5;
    assert_eq!(config.copies, 5);

    let label = tricks::parent_label();
    assert_eq!(label, "label owned by tricks");
}

struct PaperSizeCase {
    scenario: &'static str,
    paper_size: tricks::PaperSize,
    expected: &'static str,
}

#[test]
fn describes_every_paper_size() {
    let cases = [
        PaperSizeCase {
            scenario: "metric paper",
            paper_size: tricks::PaperSize::A4,
            expected: "A4 (210 x 297 mm)",
        },
        PaperSizeCase {
            scenario: "north american paper",
            paper_size: tricks::PaperSize::Letter,
            expected: "Letter (8.5 x 11 in)",
        },
    ];

    for case in cases {
        let describable: &IDescribe = &case.paper_size;

        let description = describable.describe();

        assert_eq!(description, case.expected, "scenario: {}", case.scenario);
    }
}
