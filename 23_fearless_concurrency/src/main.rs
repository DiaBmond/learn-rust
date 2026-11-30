mod message_passing_examples;
mod shared_state_examples;
mod thread_examples;

fn main() {
    println!("\n=== Threads ===");
    thread_examples::run();

    println!("\n=== Message Passing ===");
    message_passing_examples::run();

    println!("\n=== Shared-State Concurrency ===");
    shared_state_examples::run();
}
