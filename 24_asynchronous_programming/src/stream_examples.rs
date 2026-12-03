use trpl::StreamExt;

pub async fn run() {
    let values = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    // Create an iterator that doubles each value.
    let iter = values.iter().map(|n| n * 2);

    // Convert the iterator into a stream.
    let mut stream = trpl::stream_from_iter(iter);

    // Consume stream items asynchronously.
    while let Some(value) = stream.next().await {
        println!("The value was: {value}");
    }
}