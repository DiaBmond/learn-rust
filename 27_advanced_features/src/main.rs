fn main() {
    println!("=== Raw Pointers ===");
    run_raw_pointer_example();
}

fn run_raw_pointer_example() {
    let mut num = 5;

    // Create raw pointers without using unsafe.
    let r1 = &raw const num;
    let r2 = &raw mut num;

    // SAFETY: Both pointers refer to a valid, aligned,
    // and initialized i32. All accesses are sequential.
    unsafe {
        println!("r1: {}", *r1);
        println!("r2: {}", *r2);

        // Modify the value through the mutable raw pointer.
        *r2 = 20;

        println!("r2 after modification: {}", *r2);
    }

    println!("Original value: {num}");
}
