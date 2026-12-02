use std::time::Duration;

pub async fn run() {
    let (tx, mut rx) = trpl::channel();

    // Move sender ownership into the async block.
    let tx_fut = async move {
        let vals = vec![
            String::from("hi"),
            String::from("from"),
            String::from("the"),
            String::from("future"),
        ];

        for val in vals {
            tx.send(val).unwrap();
            trpl::sleep(Duration::from_millis(500)).await;
        }
    };

    // Receive messages until the channel is closed and empty.
    let rx_fut = async {
        while let Some(value) = rx.recv().await {
            println!("received '{value}'");
        }
    };

    // Run both futures concurrently.
    trpl::join(tx_fut, rx_fut).await;
}