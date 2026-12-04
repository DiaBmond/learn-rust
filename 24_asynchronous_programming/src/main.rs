mod message_passing_examples;
mod task_examples;
mod timeout_examples;
mod web_scraper;
mod yielding_examples;
mod stream_examples;
mod thread_async_examples;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    trpl::block_on(async {
        match args.len() {
            1 => {
                println!("\n=== Async Tasks ===");
                task_examples::run().await;
            }
            3 => {
                println!("\n=== Web Scraper ===");
                web_scraper::run(&args[1], &args[2]).await;
            }
            _ => {
                eprintln!("Usage: cargo run -- <url1> <url2>");
                return;
            }
        }

        println!("\n=== Message Passing ===");
        message_passing_examples::run().await;

        println!("\n=== Yielding Control ===");
        yielding_examples::run().await;

        println!("\n=== Timeout ===");
        timeout_examples::run().await;

        println!("\n=== Stream ===");
        stream_examples::run().await;

        println!("\n=== Thread Async ===");
        thread_async_examples::run().await;
    });
}