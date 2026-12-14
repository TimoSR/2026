//glob collisions are silent until use
//both modules below have a `settings_name`, and importing both with `*` compiles fine
//the error only appears at the place where the shared name is actually written

pub mod first {
    pub fn settings_name() -> String {
        return "settings of first".to_string();
    }

    pub fn first_only() -> String {
        return "first".to_string();
    }
}

pub mod second {
    pub fn settings_name() -> String {
        return "settings of second".to_string();
    }

    pub fn second_only() -> String {
        return "second".to_string();
    }
}

pub fn glob_collision_example() -> String {
    //no error here, although `settings_name` now has two candidates
    use first::*;
    use second::*;

    //names that exist in only one of the two modules work as usual
    let from_first = first_only();
    let from_second = second_only();

    //does not compile, error E0659: `settings_name` is ambiguous
    //let name = settings_name();

    //the fix: say which one, with the module prefix
    let name = first::settings_name();

    let report = format!("{} + {} -> {}", from_first, from_second, name);
    return report;
}
