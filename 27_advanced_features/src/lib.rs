// SAFETY: The exported symbol name must not conflict
// with another symbol in the linked program.
#[unsafe(no_mangle)]
pub extern "C" fn call_from_c() {
    println!("Just called a Rust function from C!");
}
