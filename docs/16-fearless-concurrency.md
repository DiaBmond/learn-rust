
# Chapter 16: Fearless Concurrency

Concurrency allows multiple tasks to make progress independently, while parallelism allows multiple tasks to execute simultaneously.

Rust uses ownership, borrowing, and its type system to prevent data races and invalid references in safe concurrent code.

## Threads

A process is a running program that can contain multiple threads of execution.

Rust's standard library uses a 1:1 threading model, where each Rust thread corresponds to an operating system thread.

### Creating Threads

The `thread::spawn()` function creates a new thread that executes a closure.

```rust
use std::thread;

let handle = thread::spawn(|| {
    println!("Hello from a spawned thread");
});

handle.join().unwrap();
```

- `thread::spawn()` creates a new thread and returns a `JoinHandle<T>`.
- `thread::sleep()` pauses the current thread.
- Thread execution order is not guaranteed.
- Spawned threads are terminated when the main thread ends the process.

### Waiting for Threads

The `join()` method blocks the calling thread until the associated thread finishes.

It returns a `Result` containing the thread's return value or an error if the thread panicked.

The position of `join()` determines when the calling thread waits.

### Moving Ownership Between Threads

The `move` keyword forces a closure to capture values by value.

```rust
let v = vec![1, 2, 3];

let handle = thread::spawn(move || {
    println!("{v:?}");
    v
});

let v = handle.join().unwrap();
```

Ownership of the vector is transferred to the spawned thread and returned through `join()`.

This prevents the original owner from dropping data while another thread is using it.

## Message Passing

Message passing allows threads to communicate by transferring values through channels.

Rust provides channels through `std::sync::mpsc`, which stands for multiple producer, single consumer.

### Creating a Channel

```rust
use std::sync::mpsc;
use std::thread;

let (tx, rx) = mpsc::channel();

thread::spawn(move || {
    let message = String::from("hello");
    tx.send(message).unwrap();
});

let received = rx.recv().unwrap();
println!("{received}");
```

- `tx` is the transmitting end of the channel.
- `rx` is the receiving end of the channel.
- `send()` sends a value through the channel.
- `recv()` blocks until a value arrives or the channel is disconnected.
- `try_recv()` attempts to receive a value without blocking.

### Transferring Ownership

Sending a non-`Copy` value through a channel transfers its ownership.

```rust
let message = String::from("hello");
tx.send(message).unwrap();
```

The sender can no longer access `message` after sending it.

A thread can send messages while continuing to perform other work.

### Sending Multiple Values

A channel can transfer multiple values over time.

The receiver can be used as an iterator:

```rust
for received in rx {
    println!("{received}");
}
```

Iteration waits for incoming messages and ends when all senders are dropped and all buffered messages have been received.

### Multiple Producers

Cloning a sender allows multiple threads to send messages through the same channel.

```rust
let (tx, rx) = mpsc::channel();
let tx1 = tx.clone();
```

Both senders communicate with the same receiver.

Messages from different producers may arrive in different orders, while messages from each individual producer preserve their sending order.

## Shared-State Concurrency

Shared-state concurrency allows multiple threads to access the same data in memory.

Unlike message passing, shared state requires mechanisms for shared ownership and synchronized access.

## Mutex<T>

A mutex (mutual exclusion) allows only one thread at a time to hold its lock and access the protected data.

```rust
use std::sync::Mutex;

let m = Mutex::new(5);

{
    let mut num = m.lock().unwrap();
    *num = 6;
}
```

- `Mutex::new()` creates a mutex containing a value.
- `lock()` waits until the lock becomes available.
- `MutexGuard<T>` provides access to the protected value.
- The lock is automatically released when the guard is dropped.

`Mutex<T>` provides interior mutability, allowing its inner value to be modified through a shared reference.

### Mutex Poisoning

A mutex may become poisoned when a thread panics while holding its lock.

Subsequent calls to `lock()` return an error that the caller can handle.

### Shared Ownership Across Threads

A mutex controls access to data but does not provide multiple ownership.

`Rc<T>` provides shared ownership but cannot safely be transferred between threads because its reference counting is not atomic.

## Arc<T>

`Arc<T>` stands for atomically reference counted.

It provides thread-safe reference counting and shared ownership across threads when its inner type satisfies the required safety bounds.

```rust
use std::sync::Arc;

let a = Arc::new(5);
let b = Arc::clone(&a);
```

`Arc::clone()` creates another owner of the same allocation without deeply copying the inner value.

Atomic reference counting introduces additional overhead compared with `Rc<T>`.

### Shared Mutable State with Arc and Mutex

Combining `Arc<T>` with `Mutex<T>` allows multiple threads to own and modify shared data safely.

```rust
use std::sync::{Arc, Mutex};
use std::thread;

let counter = Arc::new(Mutex::new(0));
let mut handles = vec![];

for _ in 0..10 {
    let counter = Arc::clone(&counter);

    let handle = thread::spawn(move || {
        let mut num = counter.lock().unwrap();
        *num += 1;
    });

    handles.push(handle);
}

for handle in handles {
    handle.join().unwrap();
}

assert_eq!(10, *counter.lock().unwrap());
```

`Arc<T>` manages shared ownership, while `Mutex<T>` manages exclusive access to the inner value.

### Comparing Shared Mutable Data

| Feature | Single-threaded | Multi-threaded |
| --- | --- | --- |
| Shared ownership | `Rc<T>` | `Arc<T>` |
| Interior mutability | `RefCell<T>` | `Mutex<T>` |
| Mutable access | `borrow_mut()` | `lock()` |
| Access guard | `RefMut<T>` | `MutexGuard<T>` |
| Combined type | `Rc<RefCell<T>>` | `Arc<Mutex<T>>` |

`RefCell<T>` enforces borrowing rules at runtime and panics on conflicting borrows.

`Mutex<T>` synchronizes access by waiting for its lock to become available.

## Concurrency Risks

### Race Condition

A race condition occurs when program behavior depends on the timing or ordering of concurrent operations.

### Data Race

A data race occurs when multiple threads access the same memory concurrently, at least one access is a write, and the accesses are not properly synchronized.

Safe Rust prevents data races through its ownership rules and type system.

### Deadlock

A deadlock occurs when threads wait indefinitely for resources held by one another.

For example:

```text
Thread A holds Lock 1 and waits for Lock 2.
Thread B holds Lock 2 and waits for Lock 1.
```

Neither thread can continue or release its lock.

Rust prevents data races but does not guarantee the absence of deadlocks or other concurrency logic errors.

## Send and Sync Traits

`Send` and `Sync` are marker traits defined in `std::marker`.

They allow Rust to enforce thread-safety requirements at compile time.

### Send

The `Send` trait indicates that ownership of a value can safely be transferred between threads.

For example, `String` implements `Send`, while `Rc<T>` does not.

### Sync

The `Sync` trait indicates that a type can safely be accessed through shared references from multiple threads.

A type `T` implements `Sync` if `&T` implements `Send`.

### Send and Sync Comparison

| Type | Send | Sync |
| --- | --- | --- |
| `i32` | Yes | Yes |
| `String` | Yes | Yes |
| `Box<i32>` | Yes | Yes |
| `Rc<i32>` | No | No |
| `RefCell<i32>` | Yes | No |
| `Arc<i32>` | Yes | Yes |
| `Mutex<i32>` | Yes | Yes |
| `Arc<Mutex<i32>>` | Yes | Yes |

Generic types implement these traits depending on their inner types and implementation.

### Automatic Implementation

Rust automatically determines whether composite types implement `Send` and `Sync` based on their components.

These marker traits have no methods to implement.

Manually implementing `Send` or `Sync` requires unsafe Rust and careful enforcement of thread-safety guarantees.

## Key Takeaways

- Threads allow tasks to execute concurrently.
- `join()` waits for a thread to finish and retrieves its result.
- Channels communicate by transferring values between threads.
- `Arc<T>` provides thread-safe shared ownership.
- `Mutex<T>` synchronizes access to shared mutable data.
- `Send` and `Sync` enforce thread-safety requirements at compile time.
- Safe Rust prevents data races and invalid references but does not eliminate all concurrency logic errors.

Choose message passing or shared-state concurrency based on the ownership, communication, and synchronization requirements of the program.
