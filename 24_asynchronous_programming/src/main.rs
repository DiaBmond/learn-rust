mod task_examples;
mod web_scraper;
mod message_passing_examples;
mod yielding_examples;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    trpl::block_on(async {
        match args.len() {
            1 => task_examples::run().await,
            3 => web_scraper::run(&args[1], &args[2]).await,
            _ => eprintln!("Usage: cargo run -- <url1> <url2>"),
        }
        message_passing_examples::run().await;
        yielding_examples::run().await;
    });
}