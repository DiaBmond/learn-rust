use std::sync::{Arc, Mutex};
use std::thread;

pub fn run() {
    basic_mutex();
    shared_counter();
}

// Explore Mutex and interior mutability in a single thread.
fn basic_mutex() {
    let m = Mutex::new(5);

    {
        // Acquire the lock and modify the inner value.
        let mut num = m.lock().unwrap();
        *num = 6;

        // MutexGuard releases the lock when dropped.
    }

    println!("m = {m:?}");
}

// Share mutable state safely across multiple threads.
fn shared_counter() {
    // Arc provides shared ownership.
    // Mutex provides exclusive access to the inner value.
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        // Clone the smart pointer, not the underlying data.
        let counter = Arc::clone(&counter);

        let handle = thread::spawn(move || {
            // Acquire exclusive access before updating the counter.
            let mut num = counter.lock().unwrap();
            *num += 1;
        });

        handles.push(handle);
    }

    // Wait for all spawned threads to finish.
    for handle in handles {
        handle.join().unwrap();
    }

    // Acquire the lock to read the final result.
    println!("Result: {}", *counter.lock().unwrap());
}
