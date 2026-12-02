use std::time::Duration;

pub async fn run() {
    let (tx, mut rx) = trpl::channel();

    // Clone the sender for multiple producers.
    let tx1 = tx.clone();

    // First producer.
    let tx1_fut = async move {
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
    };

    // Receive messages until the channel is closed.
    let rx_fut = async {
        while let Some(value) = rx.recv().await {
            println!("received '{value}'");
        }
    };

    // Second producer.
    let tx_fut = async move {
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
    };

    // Run all three futures concurrently.
    trpl::join!(tx1_fut, tx_fut, rx_fut);
}