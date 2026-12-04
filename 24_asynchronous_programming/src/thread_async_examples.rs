use std::{thread, time::Duration};

pub async fn run() {
    let (tx, mut rx) = trpl::channel();

    // Send messages from a blocking thread.
    thread::spawn(move || {
        for i in 1..11 {
            tx.send(i).unwrap();
            thread::sleep(Duration::from_secs(1));
        }
    });

    // Receive messages asynchronously.
    while let Some(message) = rx.recv().await {
        println!("{message}");
    }
}