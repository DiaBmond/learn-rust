use std::thread;
use std::time::Duration;

pub fn run() {
    let v = vec![1, 2, 3];

    // Spawn a thread and move ownership of the vector into it.
    let handle = thread::spawn(move || {
        for i in 1..10 {
            println!("hi number {i} from the spawned thread!");
            println!("Here's a vector: {v:?}");

            // Pause the current thread.
            thread::sleep(Duration::from_millis(1));
        }

        // Return ownership of the vector.
        v
    });

    // Run the main thread concurrently with the spawned thread.
    for i in 1..5 {
        println!("hi number {i} from the main thread!");
        thread::sleep(Duration::from_millis(1));
    }

    // Wait for the spawned thread and recover the vector.
    let v = handle.join().unwrap();

    println!("Main thread: {v:?}");
}
