use std::time::Duration;

pub async fn run() {
    let (tx, mut rx) = trpl::channel();

    // Create a future for sending messages.
    let tx_fut = async {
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

    // Create a future for receiving messages.
    let rx_fut = async {
        while let Some(value) = rx.recv().await {
            println!("received '{value}'");
        }
    };

    // Drive both futures concurrently.
    trpl::join(tx_fut, rx_fut).await;
}