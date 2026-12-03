use std::time::Duration;
use std::future::Future;
use std::pin::{Pin, pin};

pub async fn run() {
    let (tx, mut rx) = trpl::channel();

    // Clone the sender for multiple producers.
    let tx1 = tx.clone();

    // First producer.
    let tx1_fut = pin!(async move {
        let vals = vec![
            String::from("hi"),
            String::from("from"),
            String::from("the"),
            String::from("future"),
        ];

        for val in vals {
            tx1.send(val).unwrap();
            trpl::sleep(Duration::from_millis(500)).await;
        }
    });

    // Receive messages until the channel is closed.
    let rx_fut = pin!(async {
        while let Some(value) = rx.recv().await {
            println!("received '{value}'");
        }
    });

    // Second producer.
    let tx_fut = pin!(async move {
        let vals = vec![
            String::from("more"),
            String::from("messages"),
            String::from("for"),
            String::from("you"),
        ];

        for val in vals {
            tx.send(val).unwrap();
            trpl::sleep(Duration::from_millis(1500)).await;
        }
    });

    // Run all three futures concurrently.
    let futures: Vec<Pin<&mut dyn Future<Output = ()>>> =
    vec![tx1_fut, rx_fut, tx_fut];

    trpl::join_all(futures).await;
}