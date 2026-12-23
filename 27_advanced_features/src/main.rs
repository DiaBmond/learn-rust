use std::ffi::c_int;
use std::slice;
use std::sync::atomic::{AtomicU32, Ordering};

static HELLO_WORLD: &str = "Hello, world!";
static mut COUNTER: u32 = 0;
static ATOMIC_COUNTER: AtomicU32 = AtomicU32::new(0);

// SAFETY: The declaration matches the C standard library's
// abs function signature and ABI.
unsafe extern "C" {
    fn abs(input: c_int) -> c_int;
}

fn main() {
    println!("=== Raw Pointers ===");
    run_raw_pointer_example();

    println!("\n=== Unsafe Functions ===");
    run_unsafe_function_example();

    println!("\n=== Safe Abstractions ===");
    run_safe_abstraction_example();

    println!("\n=== Foreign Function Interface ===");

    if cfg!(miri) {
        println!("Skipping external C function calls under Miri.");
    } else {
        run_ffi_example();
    }

    println!("\n=== Static Variables ===");
    run_static_variable_example();

    println!("\n=== Unsafe Traits ===");
    run_unsafe_trait_example();

    println!("\n=== Unions ===");
    run_union_example();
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

fn run_safe_abstraction_example() {
    let mut numbers = [1, 2, 3, 4, 5, 6];

    let (left, right) = split_at_mut(&mut numbers, 3);

    assert_eq!(left, &[1, 2, 3]);
    assert_eq!(right, &[4, 5, 6]);

    println!("Left slice: {left:?}");
    println!("Right slice: {right:?}");

    // Modify both slices independently.
    left[0] = 10;
    right[0] = 40;

    println!("Original array: {numbers:?}");
}

/// Splits a mutable slice into two non-overlapping mutable slices.
///
/// # Panics
///
/// Panics if `mid` is greater than the slice length.
fn split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    let ptr = values.as_mut_ptr();

    assert!(mid <= len);

    // SAFETY: The pointer comes from a valid mutable slice.
    // The bounds check ensures that both resulting slices
    // are within the original allocation and do not overlap.
    unsafe {
        (
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

fn run_ffi_example() {
    // SAFETY: The absolute value of -3 is representable as c_int.
    let result = unsafe { abs(-3) };

    println!("Absolute value according to C: {result}");

    println!(
        "Absolute value through safe wrapper: {}",
        absolute_value(-10)
    );
}

/// Returns the absolute value using the C standard library.
///
/// # Panics
///
/// Panics if the absolute value cannot be represented as c_int.
fn absolute_value(input: c_int) -> c_int {
    assert!(input != c_int::MIN);

    // SAFETY: The bounds check ensures that the absolute
    // value is representable as c_int.
    unsafe { abs(input) }
}

fn run_static_variable_example() {
    // Access an immutable static variable.
    println!("Immutable static: {HELLO_WORLD}");

    // SAFETY: No other thread accesses COUNTER,
    // and no references to COUNTER exist.
    unsafe {
        add_to_count(3);
        add_to_count(2);

        let count = COUNTER;
        println!("Mutable static counter: {count}");
    }

    // Modify a static counter using atomic operations.
    ATOMIC_COUNTER.fetch_add(3, Ordering::Relaxed);
    ATOMIC_COUNTER.fetch_add(2, Ordering::Relaxed);

    let count = ATOMIC_COUNTER.load(Ordering::Relaxed);

    println!("Atomic counter: {count}");
}

/// Increments the mutable static counter.
///
/// # Safety
///
/// The caller must ensure exclusive access to COUNTER
/// during the operation.
unsafe fn add_to_count(inc: u32) {
    // SAFETY: The caller guarantees exclusive access.
    unsafe {
        COUNTER += inc;
    }
}

/// A type that can be safely initialized with zeroed memory.
///
/// # Safety
///
/// An all-zero byte pattern must represent a valid value
/// of the implementing type.
unsafe trait Zeroable: Copy {}

// SAFETY: An all-zero byte pattern represents 0.
unsafe impl Zeroable for u32 {}

// SAFETY: An all-zero byte pattern represents false.
unsafe impl Zeroable for bool {}

fn zero_value<T: Zeroable>() -> T {
    // SAFETY: The Zeroable trait guarantees that
    // an all-zero byte pattern is valid for T.
    unsafe { std::mem::zeroed() }
}

fn run_unsafe_trait_example() {
    let number: u32 = zero_value();
    let flag: bool = zero_value();

    println!("Zeroed u32: {number}");
    println!("Zeroed bool: {flag}");
}

#[repr(C)]
union Data {
    integer: u32,
    decimal: f32,
}

fn run_union_example() {
    let mut data = Data { integer: 42 };

    // SAFETY: The integer field was initialized.
    unsafe {
        println!("Integer: {}", data.integer);
    }

    // Writing to a union field is safe.
    data.decimal = 3.5;

    // SAFETY: The decimal field was initialized.
    unsafe {
        println!("Decimal: {}", data.decimal);
    }

    println!("Union size: {} bytes", std::mem::size_of::<Data>());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_at_middle() {
        let mut numbers = [1, 2, 3, 4];

        let (left, right) = split_at_mut(&mut numbers, 2);

        assert_eq!(left, &[1, 2]);
        assert_eq!(right, &[3, 4]);

        left[0] = 10;
        right[0] = 30;

        assert_eq!(numbers, [10, 2, 30, 4]);
    }

    #[test]
    fn split_at_boundaries() {
        let mut numbers = [1, 2, 3];

        let (left, right) = split_at_mut(&mut numbers, 0);

        assert!(left.is_empty());
        assert_eq!(right, &[1, 2, 3]);

        let (left, right) = split_at_mut(&mut numbers, 3);

        assert_eq!(left, &[1, 2, 3]);
        assert!(right.is_empty());
    }

    #[test]
    #[should_panic]
    fn split_out_of_bounds() {
        let mut numbers = [1, 2, 3];

        split_at_mut(&mut numbers, 4);
    }
}
