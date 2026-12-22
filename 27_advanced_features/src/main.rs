fn main() {
    println!("=== Raw Pointers ===");
    run_raw_pointer_example();

    println!("\n=== Unsafe Functions ===");
    run_unsafe_function_example();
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

fn run_unsafe_function_example() {
    let num = 10;
    let ptr = &raw const num;

    // SAFETY: The pointer refers to a valid, aligned,
    // and initialized i32 that is safe to read.
    let value = unsafe { read_value(ptr) };

    println!("Value: {value}");
}

/// Reads an integer through a raw pointer.
///
/// # Safety
///
/// The pointer must be valid, aligned, and initialized
/// for reading an i32.
unsafe fn read_value(ptr: *const i32) -> i32 {
    // SAFETY: The caller must uphold the documented safety contract.
    unsafe { *ptr }
}
