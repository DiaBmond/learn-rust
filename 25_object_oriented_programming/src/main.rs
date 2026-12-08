use object_oriented_programming::AveragedCollection;
use object_oriented_programming::blog::Post;
use object_oriented_programming::blog_typed::Post as TypedPost;
use object_oriented_programming::gui::{Button, Draw, Screen};

struct SelectBox {
    width: u32,
    height: u32,
    options: Vec<String>,
}

impl Draw for SelectBox {
    fn draw(&self) {
        println!(
            "Drawing SelectBox: {:?} ({}x{})",
            self.options, self.width, self.height
        );
    }
}

fn run_typed_blog_example() {
    let mut post = TypedPost::new();

    post.add_text("I ate a salad for lunch today");

    // Request a review and approve once.
    let post = post.request_review();
    let post = post.approve();

    // Reject the post after the first approval.
    let mut post = post.reject();

    // Edit the draft again.
    post.add_text(". It was delicious!");

    // Request another review.
    let post = post.request_review();

    // First approval.
    let post = post.approve();

    // Second approval.
    let post = post.approve();

    assert_eq!(
        "I ate a salad for lunch today. It was delicious!",
        post.content()
    );

    println!("{}", post.content());
}

fn run_gui_example() {
    let screen = Screen {
        components: vec![
            Box::new(SelectBox {
                width: 75,
                height: 10,
                options: vec![
                    String::from("Yes"),
                    String::from("Maybe"),
                    String::from("No"),
                ],
            }),
            Box::new(Button {
                width: 50,
                height: 10,
                label: String::from("OK"),
            }),
        ],
    };

    screen.run();
}

fn run_encapsulation_example() {
    let mut collection = AveragedCollection::default();

    collection.add(10);
    collection.add(20);
    collection.add(30);

    println!("Average: {}", collection.average());

    collection.remove();

    println!("Average: {}", collection.average());
}
fn run_blog_example() {
    let mut post = Post::new();

    post.add_text("I ate a salad for lunch today");
    assert_eq!("", post.content());

    // Request a review and approve once.
    post.request_review();
    post.approve();
    assert_eq!("", post.content());

    // Reject the post and reset approvals.
    post.reject();
    assert_eq!("", post.content());

    // Approving a draft should have no effect.
    post.approve();
    assert_eq!("", post.content());

    // Editing is allowed in the draft state.
    post.add_text(". It was delicious!");
    post.request_review();

    // Editing should have no effect during review.
    post.add_text(" This should not be added.");

    // First approval should not publish the post.
    post.approve();
    assert_eq!("", post.content());

    // Second approval should publish the post.
    post.approve();
    assert_eq!(
        "I ate a salad for lunch today. It was delicious!",
        post.content()
    );

    // Editing should have no effect after publication.
    post.add_text(" This should not be added either.");
    assert_eq!(
        "I ate a salad for lunch today. It was delicious!",
        post.content()
    );

    println!("{}", post.content());
}

fn main() {
    println!("=== Encapsulation ===");
    run_encapsulation_example();

    println!("\n=== Trait Objects ===");
    run_gui_example();

    println!("\n=== State Pattern ===");
    run_blog_example();

    println!("\n=== Typestate Pattern ===");
    run_typed_blog_example();
}
