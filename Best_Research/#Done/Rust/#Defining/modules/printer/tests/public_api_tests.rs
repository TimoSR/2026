//an integration test: the folder `tests` next to `src`
//every file in it is compiled as its own crate that depends on `printer`
//so it sees only the public api, exactly like an outside caller
//compare with printer/src/tricks/tests, which is a child module and sees private items
use printer;

//the tests use the types through their contract
type IDescribe = dyn printer::tricks::IDescribeContract;

/// An outside caller creates a config, sets the copies through the setter
/// and asks for the description through the contract.
#[test]
fn describes_a_config_like_an_outside_caller() {
    let mut config = printer::tricks::PrinterConfig::new("Office");
    config.set_copies(2);
    let describable: &IDescribe = &config;

    let description = describable.describe();

    assert_eq!(description, "Office x2");

    //do not compile here, both are private to `printer::tricks`:
    //config.copies = 5;
    //printer::tricks::parent_label();
}

/// The flattened function is reachable at the crate root, its module is not.
#[test]
fn reaches_flattened_items_at_the_crate_root() {
    printer::print_banner();

    //does not compile, the module `banner` is private:
    //printer::banner::print_banner();
}

struct CopiesCase {
    scenario: &'static str,
    copies: u32,
    expected: &'static str,
}

#[test]
fn describes_the_number_of_copies() {
    let cases = [
        CopiesCase {
            scenario: "a single copy",
            copies: 1,
            expected: "Office x1",
        },
        CopiesCase {
            scenario: "several copies",
            copies: 25,
            expected: "Office x25",
        },
        CopiesCase {
            scenario: "no copies at all",
            copies: 0,
            expected: "Office x0",
        },
    ];

    for case in cases {
        let mut config = printer::tricks::PrinterConfig::new("Office");
        config.set_copies(case.copies);
        let describable: &IDescribe = &config;

        let description = describable.describe();

        assert_eq!(description, case.expected, "scenario: {}", case.scenario);
    }
}
