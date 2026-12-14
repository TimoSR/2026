//lint behaviour differs between a library and an executable

//nobody calls this function, and there is still no warning:
//it is `pub` in a library, so some caller outside the crate might use it
pub fn unused_in_library() {}

//the same function in src/main.rs does give a "never used" warning (see `unused_in_executable`)
//an executable has no outside callers, so the compiler knows the function is dead
