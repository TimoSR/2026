unsafe extern "C" {
    fn asm_add(a: i64, b: i64) -> i64;
}

fn add(a: i64, b: i64) -> i64 {
    a + b
}

fn main() 
{
    let a: i64 = 1;
    let b: i64 = 2;
    let sum: i64 = a + b;

    let asm_add_result: i64 = unsafe { asm_add(a, b) };

    std::println!("Normal addition: {a} + {b} = {sum}");
    std::println!("Using add function: {a} + {b} = {}", add(a, b));
    std::println!("Using asm addition: {a} + {b} = {asm_add_result}");
}