use trpl::{Either, Html};

/// Race two URLs and display the first completed result.
pub async fn run(url1: &str, url2: &str) {
    // Create two lazy futures.
    let title_fut_1 = page_title(url1);
    let title_fut_2 = page_title(url2);

    // Run both futures concurrently and select the winner.
    let (url, maybe_title) = match trpl::select(title_fut_1, title_fut_2).await {
        Either::Left(left) => left,
        Either::Right(right) => right,
    };

    println!("{url} returned first");

    match maybe_title {
        Some(title) => println!("Its page title was: '{title}'"),
        None => println!("It had no title."),
    }
}

/// Fetch a web page and extract its title.
async fn page_title(url: &str) -> (&str, Option<String>) {
    let response_text = trpl::get(url).await.text().await;

    let title = Html::parse(&response_text)
        .select_first("title")
        .map(|title| title.inner_html());

    (url, title)
}
