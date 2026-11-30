use std::sync::mpsc;
use std::thread;
use std::time::Duration;

pub fn run() {
    // Create a multiple-producer, single-consumer channel.
    let (tx, rx) = mpsc::channel();

    // Clone the sender to share the same channel.
    let tx1 = tx.clone();

    // First producer.
    thread::spawn(move || {
        let vals = vec![
            String::from("hi"),
            String::from("from"),
            String::from("the"),
            String::from("thread"),
        ];

        for val in vals {
            // Transfer ownership of each message.
            tx.send(val).unwrap();
            thread::sleep(Duration::from_secs(1));
        }
    });

    // Second producer.
    thread::spawn(move || {
        let vals = vec![
            String::from("more"),
            String::from("messages"),
            String::from("for"),
            String::from("you"),
        ];

        for val in vals {
            tx1.send(val).unwrap();
            thread::sleep(Duration::from_secs(1));
        }
    });

    // Receive messages until all senders are dropped
    // and all pending messages have been received.
    for received in rx {
        println!("Got: {received}");
    }
}
