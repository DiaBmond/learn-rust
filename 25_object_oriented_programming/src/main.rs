use object_oriented_programming::AveragedCollection;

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

fn main() {
    println!("=== Encapsulation ===");
    run_encapsulation_example();

    println!("\n=== Trait Objects ===");
    run_gui_example();
}
