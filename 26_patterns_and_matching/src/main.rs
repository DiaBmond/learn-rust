fn main() {
    println!("=== Match Arms ===");
    run_match_arms_example();

    println!("\n=== Let Statements ===");
    run_let_statements_example();

    println!("\n=== Conditional If Let ===");
    run_if_let_example();

    println!("\n=== While Let Loops ===");
    run_while_let_example();

    println!("\n=== For Loops ===");
    run_for_loop_example();

    println!("\n=== Function Parameters ===");
    run_function_parameters_example();

    println!("\n=== Closure Parameters ===");
    run_closure_parameters_example();

    println!("\n=== Refutability ===");
    run_refutability_example();

    println!("\n=== Literal and Named Variable Patterns ===");
    run_literal_and_variable_patterns_example();

    println!("\n=== Or and Range Patterns ===");
    run_or_and_range_patterns_example();

    println!("\n=== Destructuring Patterns ===");
    run_destructuring_patterns_example();

    println!("\n=== Nested Enum Patterns ===");
    run_nested_enum_patterns_example();

    println!("\n=== Ignoring Values ===");
    run_ignoring_values_example();

    println!("\n=== Match Guards ===");
    run_match_guards_example();

    println!("\n=== At Bindings ===");
    run_at_bindings_example();
}

fn run_match_arms_example() {
    let x = Some(5);

    // Match and destructure an Option value.
    match x {
        Some(i) => println!("Value: {}", i + 1),
        None => println!("No value"),
    }

    let number = 10;

    // Use a named catch-all pattern.
    match number {
        1 => println!("One"),
        2 => println!("Two"),
        other => println!("Other number: {other}"),
    }

    // Use a wildcard pattern without creating a binding.
    match number {
        1 => println!("One"),
        2 => println!("Two"),
        _ => println!("Other number"),
    }
}

fn run_let_statements_example() {
    // Bind a value to a variable.
    let x = 5;
    println!("x = {x}");

    // Destructure a tuple.
    let (x, y, z) = (1, 2, 3);
    println!("x = {x}, y = {y}, z = {z}");

    // Ignore a tuple element using a wildcard.
    let (x, y, _) = (1, 2, 3);
    println!("x = {x}, y = {y}");

    // Ignore the remaining tuple elements.
    let (x, ..) = (1, 2, 3);
    println!("x = {x}");
}

fn run_if_let_example() {
    let favorite_color: Option<&str> = None;
    let is_tuesday = false;
    let age: Result<u8, _> = "34".parse();

    // Combine pattern matching with boolean conditions.
    if let Some(color) = favorite_color {
        println!("Using your favorite color, {color}, as the background");
    } else if is_tuesday {
        println!("Tuesday is green day!");
    } else if let Ok(age) = age {
        if age > 30 {
            println!("Using purple as the background color");
        } else {
            println!("Using orange as the background color");
        }
    } else {
        println!("Using blue as the background color");
    }
}

fn run_while_let_example() {
    let (tx, rx) = std::sync::mpsc::channel();

    let sender = std::thread::spawn(move || {
        for value in [1, 2, 3] {
            tx.send(value).unwrap();
        }
    });

    // Receive messages while the pattern matches.
    while let Ok(value) = rx.recv() {
        println!("{value}");
    }

    sender.join().unwrap();
}

fn run_for_loop_example() {
    let values = ['a', 'b', 'c'];

    // Destructure each tuple produced by enumerate.
    for (index, value) in values.iter().enumerate() {
        println!("{value} is at index {index}");
    }
}

fn run_function_parameters_example() {
    let point = (3, 5);

    print_coordinates(&point);
}

// Destructure a tuple reference in a function parameter.
fn print_coordinates(&(x, y): &(i32, i32)) {
    println!("Current location: ({x}, {y})");
}

fn run_closure_parameters_example() {
    let points = [(1, 2), (3, 4), (5, 6)];

    // Destructure tuple references in a closure parameter.
    points.iter().for_each(|&(x, y)| {
        println!("({x}, {y})");
    });
}

fn run_refutability_example() {
    // Irrefutable variable pattern.
    let x = 5;
    println!("Variable binding: {x}");

    // Irrefutable tuple pattern.
    let (x, y) = (10, 20);
    println!("Tuple binding: ({x}, {y})");

    // Refutable pattern with a successful match.
    print_option_value(Some(5));

    // Refutable pattern with a failed match.
    print_option_value(None);
}

fn print_option_value(value: Option<i32>) {
    // Handle a failed match with an early return.
    let Some(x) = value else {
        println!("No value");
        return;
    };

    println!("Matched value: {x}");
}

fn run_literal_and_variable_patterns_example() {
    let number = 1;

    // Match literal values.
    match number {
        1 => println!("One"),
        2 => println!("Two"),
        3 => println!("Three"),
        _ => println!("Something else"),
    }

    let x = Some(5);
    let y = 10;

    // Create a new binding that shadows the outer variable.
    match x {
        Some(50) => println!("Got 50"),
        Some(y) => println!("Matched, y = {y}"),
        _ => println!("Default case, x = {x:?}"),
    }

    println!("At the end: x = {x:?}, y = {y}");
}

fn run_or_and_range_patterns_example() {
    let number = 3;

    // Match multiple alternative patterns.
    match number {
        1 | 3 => println!("One or three"),
        2 => println!("Two"),
        _ => println!("Something else"),
    }

    let number = 5;

    // Match an inclusive numeric range.
    match number {
        1..=5 => println!("One through five"),
        _ => println!("Outside the range"),
    }

    let letter = 'c';

    // Match inclusive character ranges.
    match letter {
        'a'..='j' => println!("Early ASCII letter"),
        'k'..='z' => println!("Late ASCII letter"),
        _ => println!("Something else"),
    }
}

fn run_destructuring_patterns_example() {
    struct Point {
        x: i32,
        y: i32,
    }

    let p = Point { x: 0, y: 7 };

    // Destructure fields into differently named variables.
    let Point { x: a, y: b } = p;
    println!("Explicit bindings: a = {a}, b = {b}");

    // Destructure fields using shorthand syntax.
    let Point { x, y } = p;
    println!("Shorthand bindings: x = {x}, y = {y}");

    // Combine literal matching with variable bindings.
    let points = [
        Point { x: 0, y: 0 },
        Point { x: 5, y: 0 },
        Point { x: 0, y: 7 },
        Point { x: 3, y: 5 },
    ];

    for point in points {
        match point {
            Point { x: 0, y: 0 } => println!("At the origin"),
            Point { x, y: 0 } => println!("On the x axis at {x}"),
            Point { x: 0, y } => println!("On the y axis at {y}"),
            Point { x, y } => {
                println!("On neither axis: ({x}, {y})");
            }
        }
    }

    // Destructure nested tuples and structs.
    let ((feet, inches), Point { x, y }) = ((3, 10), Point { x: 3, y: -10 });

    println!("Measurement: {feet} feet, {inches} inches");
    println!("Coordinates: ({x}, {y})");

    // Ignore remaining struct fields.
    let Point { x, .. } = p;
    println!("Only x: {x}");
}

fn run_nested_enum_patterns_example() {
    enum Color {
        Rgb(i32, i32, i32),
        Hsv(i32, i32, i32),
    }

    enum Message {
        Quit,
        Move { x: i32, y: i32 },
        Write(String),
        ChangeColor(Color),
    }

    let messages = [
        Message::Quit,
        Message::Move { x: 10, y: 20 },
        Message::Write(String::from("Hello, Rust!")),
        Message::ChangeColor(Color::Rgb(255, 0, 0)),
        Message::ChangeColor(Color::Hsv(0, 160, 255)),
    ];

    for message in messages {
        match message {
            // Match a unit-like variant.
            Message::Quit => {
                println!("Quit message");
            }

            // Destructure a struct-like variant.
            Message::Move { x, y } => {
                println!("Move to ({x}, {y})");
            }

            // Destructure a tuple-like variant.
            Message::Write(text) => {
                println!("Text message: {text}");
            }

            // Destructure nested enum variants.
            Message::ChangeColor(Color::Rgb(r, g, b)) => {
                println!("RGB: ({r}, {g}, {b})");
            }

            Message::ChangeColor(Color::Hsv(h, s, v)) => {
                println!("HSV: ({h}, {s}, {v})");
            }
        }
    }
}

fn run_ignoring_values_example() {
    // Ignore an entire function parameter.
    print_y(3, 4);

    // Ignore inner values while matching enum variants.
    let mut setting_value = Some(5);
    let new_setting_value = Some(10);

    match (setting_value, new_setting_value) {
        (Some(_), Some(_)) => {
            println!("Can't overwrite an existing customized value");
        }
        _ => {
            setting_value = new_setting_value;
        }
    }

    println!("Setting is {setting_value:?}");

    let numbers = (2, 4, 8, 16, 32);

    // Ignore specific tuple elements.
    let (first, _, third, _, fifth) = numbers;
    println!("Selected numbers: {first}, {third}, {fifth}");

    // Create an intentionally unused variable.
    let _unused = 5;

    // Match without moving the inner String.
    let s = Some(String::from("Hello!"));

    match s {
        Some(_) => println!("Found a string"),
        None => println!("No string"),
    }

    println!("Original value: {s:?}");

    // Ignore all remaining elements in the middle.
    let (first, .., last) = numbers;
    println!("First and last: {first}, {last}");

    // Combine wildcard and rest patterns.
    let (_, second, ..) = numbers;
    println!("Second number: {second}");
}

fn print_y(_: i32, y: i32) {
    println!("Only using y: {y}");
}

fn run_match_guards_example() {
    // Use a guard to distinguish even and odd numbers.
    for num in [Some(4_i32), Some(5), None] {
        match num {
            Some(x) if x % 2 == 0 => {
                println!("The number {x} is even");
            }
            Some(x) => {
                println!("The number {x} is odd");
            }
            None => println!("No number"),
        }
    }

    // Compare a pattern binding with an outer variable.
    let y = 10;

    for x in [Some(5), Some(10), Some(50), None] {
        match x {
            Some(50) => println!("Got 50"),
            Some(n) if n == y => println!("Matched, n = {n}"),
            _ => println!("Default case, x = {x:?}"),
        }
    }

    println!("Outer y = {y}");

    // Apply a guard to every alternative pattern.
    let x = 4;

    for enabled in [false, true] {
        match x {
            4 | 6 | 8 if enabled => println!("Yes"),
            _ => println!("No"),
        }
    }
}

fn run_at_bindings_example() {
    enum Message {
        Hello { id: i32 },
    }

    let messages = [
        Message::Hello { id: 5 },
        Message::Hello { id: 11 },
        Message::Hello { id: 20 },
    ];

    for message in messages {
        match message {
            // Match a range and bind the matched value.
            Message::Hello { id: id @ 3..=7 } => {
                println!("Found an id in range: {id}");
            }

            // Match a range without creating a binding.
            Message::Hello { id: 10..=12 } => {
                println!("Found an id in another range");
            }

            // Bind any remaining value.
            Message::Hello { id } => {
                println!("Found some other id: {id}");
            }
        }
    }
}
