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
