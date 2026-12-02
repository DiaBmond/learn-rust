mod web_scraper;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    trpl::block_on(async {
        web_scraper::run(&args[1], &args[2]).await;
    });
}
