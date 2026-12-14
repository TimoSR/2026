//the `examples` folder: small demo programs that show how to use the library
//like src/bin, cargo finds every file here automatically and each one has its own `fn main`
//unlike src/bin, they are not installed or shipped as executables of the package
//run with: cargo run --example quick_start
use modules::greeter;
use printer;

fn main() {
    printer::print_banner();
    printer::hello_world();
    greeter::say_goodbye();
}
