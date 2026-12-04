# Chapter 17: Fundamentals of Asynchronous Programming

Asynchronous programming allows multiple operations to make progress without blocking a thread while waiting for results.

Rust supports asynchronous programming through futures, async functions, tasks, streams, and external async runtimes.

## Synchronous and Asynchronous Programming

- Synchronous operations execute sequentially and may block the calling thread.
- Asynchronous operations can suspend execution while waiting for a result.
- Concurrency allows multiple operations to make progress during overlapping periods.
- Parallelism allows multiple operations to execute simultaneously.

Async programming is particularly useful for I/O-bound workloads.

## Futures and Async Syntax

A future represents a computation that may not have completed yet.

Rust futures are lazy and must be polled to make progress.

### Async and Await

The `async` keyword creates a future, while `.await` waits asynchronously for its result.

```rust
async fn get_number() -> i32 {
    10
}
```

Calling `get_number()` returns a future rather than an immediate `i32`.

```rust
let number = get_number().await;
```

An await point allows execution to suspend if the future is not ready.

The compiler transforms async functions and blocks into state machines that preserve the data needed between await points.

## Async Runtime

Rust does not provide a built-in async runtime in its standard library.

An async runtime is responsible for scheduling tasks, polling futures, and coordinating asynchronous operations.

This chapter uses the `trpl` crate, which provides APIs built primarily on Tokio and the futures crate.

```rust
fn main() {
    trpl::block_on(async {
        let number = get_number().await;
        println!("{number}");
    });
}
```

`block_on()` drives a future to completion while blocking the calling thread.

## Async Tasks

An async task is a unit of asynchronous work managed by a runtime.

```rust
let handle = trpl::spawn_task(async {
    println!("Hello from an async task");
});

handle.await.unwrap();
```

- `spawn_task()` schedules a new asynchronous task.
- Awaiting its handle waits for the task to finish.
- Multiple tasks can execute concurrently without requiring a dedicated thread for each task.

### Blocking and Asynchronous Sleep

```rust
thread::sleep(Duration::from_secs(1));

trpl::sleep(Duration::from_secs(1)).await;
```

`thread::sleep()` blocks the current thread.

`trpl::sleep().await` suspends asynchronous execution while allowing the runtime to perform other work.

## Combining Futures

Multiple futures can be combined to execute concurrently.

### Join

The `join()` function waits for two futures to complete.

```rust
trpl::join(future1, future2).await;
```

The `join!` macro supports multiple futures whose number is known at compile time.

```rust
trpl::join!(future1, future2, future3);
```

The `join_all()` function waits for a collection of futures whose number may be determined at runtime.

```rust
trpl::join_all(futures).await;
```

### Select

The `select()` function waits for the first of two futures to complete.

```rust
match trpl::select(future1, future2).await {
    Either::Left(value) => println!("{value:?}"),
    Either::Right(value) => println!("{value:?}"),
}
```

The result identifies which future completed first.

The remaining future is dropped, although external operations it started may continue.

### Comparing Future Combinations

| API | Behavior |
| --- | --- |
| `join()` | Waits for two futures |
| `join!()` | Waits for multiple futures |
| `join_all()` | Waits for a collection of futures |
| `select()` | Returns the first completed future |

## Async Message Passing

Async channels allow tasks and threads to communicate by transferring values.

```rust
let (tx, mut rx) = trpl::channel();

let tx_fut = async move {
    tx.send(String::from("hello")).unwrap();
};

let rx_fut = async {
    while let Some(message) = rx.recv().await {
        println!("{message}");
    }
};

trpl::join(tx_fut, rx_fut).await;
```

- `send()` transfers a value through the channel.
- `recv().await` waits asynchronously for an incoming message.
- Cloning a sender allows multiple producers.
- The receiver returns `None` when all senders are dropped and buffered messages are exhausted.

### Moving Ownership into Async Blocks

The `async move` syntax captures values by value.

Moving a sender into an async block allows it to be dropped when the future completes, preventing the receiver from waiting indefinitely for a sender that is no longer needed.

## Cooperative Multitasking

Async tasks cooperate by yielding control when they cannot make further progress.

Blocking operations or long computations without yielding can prevent other futures from making progress on the same thread.

```rust
trpl::yield_now().await;
```

`yield_now()` gives the runtime an opportunity to execute other work without introducing a fixed delay.

An await point does not necessarily suspend execution if the awaited future is already ready.

## Building Async Abstractions

Futures can be composed to create reusable asynchronous behavior.

### Custom Timeout

```rust
use std::{future::Future, time::Duration};
use trpl::Either;

async fn timeout<F: Future>(
    future_to_try: F,
    max_time: Duration,
) -> Result<F::Output, Duration> {
    match trpl::select(
        future_to_try,
        trpl::sleep(max_time),
    ).await {
        Either::Left(output) => Ok(output),
        Either::Right(_) => Err(max_time),
    }
}
```

The timeout races a future against an asynchronous timer.

It returns the future's output if the operation completes first, or an error if the timer completes first.

An async timeout cannot forcibly interrupt blocking code that does not yield control.

## Streams

A stream represents an asynchronous sequence of values.

Unlike a future, which produces a single output, a stream can produce multiple items over time.

```rust
use trpl::StreamExt;

let values = [1, 2, 3, 4, 5];
let iter = values.iter().map(|n| n * 2);
let mut stream = trpl::stream_from_iter(iter);

while let Some(value) = stream.next().await {
    println!("{value}");
}
```

- `stream_from_iter()` converts an iterator into a stream.
- `next().await` waits for the next available item.
- `Some(value)` represents an available item.
- `None` indicates that the stream has ended.

Streams are useful for processing incoming messages and data that becomes available incrementally.

## The Future Trait

The `Future` trait defines the fundamental interface for asynchronous computations.

```rust
use std::pin::Pin;
use std::task::{Context, Poll};

pub trait Future {
    type Output;

    fn poll(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Self::Output>;
}
```

- `Output` specifies the future's result type.
- `poll()` drives the future and checks its readiness.
- `Context` provides information used to coordinate future wakeups.

### Poll

```rust
pub enum Poll<T> {
    Ready(T),
    Pending,
}
```

`Poll::Ready(value)` indicates that the future has completed.

`Poll::Pending` indicates that the future is not ready and must be polled again later.

The runtime coordinates polling and wakeups instead of continuously checking pending futures.

A completed future should generally not be polled again.

## Pin and Unpin

Async state machines may contain references to their own internal data.

Moving a self-referential value in memory can invalidate its internal references.

### Pin

`Pin<P>` wraps a pointer-like type and enforces pinning guarantees on the referenced value.

```rust
Pin<&mut T>
Pin<Box<T>>
```

A pinned value that does not implement `Unpin` must remain at the same memory location until it is dropped.

The pointer itself can still be moved without moving the referenced value.

Directly awaiting a future handles pinning automatically.

### Unpin

`Unpin` is a marker trait indicating that a type does not depend on pinning guarantees.

- Most ordinary Rust types implement `Unpin`.
- Compiler-generated async futures generally do not implement `Unpin`.
- A type that does not implement `Unpin` can still be moved before it is pinned.

### Pinning Futures in a Collection

Different async blocks produce distinct concrete future types, even when their output types are identical.

Trait objects allow these futures to be stored in the same collection.

```rust
use std::future::Future;
use std::pin::{Pin, pin};

let future1 = pin!(async {
    println!("First future");
});

let future2 = pin!(async {
    println!("Second future");
});

let futures: Vec<Pin<&mut dyn Future<Output = ()>>> =
    vec![future1, future2];

trpl::join_all(futures).await;
```

Pinning allows the collection to move its pointers without moving the underlying pinned futures.

## The Stream Trait

The `Stream` trait combines the sequence behavior of iterators with the readiness behavior of futures.

```rust
trait Stream {
    type Item;

    fn poll_next(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Self::Item>>;
}
```

The return type represents three possible states:

- `Poll::Pending`: the next item is not ready.
- `Poll::Ready(Some(value))`: an item is available.
- `Poll::Ready(None)`: the stream has ended.

### StreamExt

`StreamExt` is an extension trait that provides convenient methods for working with streams.

Its `next()` method returns a future that can be awaited.

The extension trait is automatically implemented for types implementing `Stream`, although individual methods may require additional trait bounds.

### Comparing Iterator, Future, and Stream

| Feature | Iterator | Future | Stream |
| --- | --- | --- | --- |
| Result | Sequence | Single output | Async sequence |
| Associated type | `Item` | `Output` | `Item` |
| Core method | `next()` | `poll()` | `poll_next()` |
| Return type | `Option<T>` | `Poll<T>` | `Poll<Option<T>>` |

## Futures, Tasks, and Threads

Threads and asynchronous programming provide complementary approaches to concurrency.

- Threads are managed by the operating system.
- Tasks are managed by an async runtime.
- Futures represent individual asynchronous computations.
- A task can coordinate multiple futures.
- A thread can execute multiple async tasks over time.

Multithreaded runtimes can distribute tasks across worker threads.

### Work Stealing

Work stealing is a scheduling technique that allows worker threads to take available tasks from other workers to improve resource utilization.

### CPU-bound and I/O-bound Workloads

| Workload | Suitable approach |
| --- | --- |
| CPU-intensive computation | Threads |
| Image or video processing | Threads |
| Network requests | Async |
| Database operations | Async |
| Incoming messages | Async |
| Mixed workloads | Threads and async |

These are general guidelines rather than strict rules.

### Combining Threads and Async

Synchronous threads can communicate with asynchronous tasks through channels.

```rust
use std::{thread, time::Duration};

let (tx, mut rx) = trpl::channel();

thread::spawn(move || {
    for i in 1..11 {
        tx.send(i).unwrap();
        thread::sleep(Duration::from_secs(1));
    }
});

trpl::block_on(async {
    while let Some(message) = rx.recv().await {
        println!("{message}");
    }
});
```

The thread performs blocking operations while the async task receives messages without blocking a runtime worker while waiting.

## Key Takeaways

- Futures represent computations that may not be ready yet.
- Async functions and blocks create lazy futures.
- `.await` allows asynchronous execution to suspend and resume.
- Runtimes schedule tasks and drive futures to completion.
- Futures can be combined using join and select operations.
- Async channels support communication between tasks and threads.
- Cooperative multitasking requires tasks to yield control.
- Streams represent asynchronous sequences of values.
- Pin and Unpin enforce memory-location guarantees for address-sensitive types.
- Threads and async can work together to handle CPU-bound and I/O-bound workloads efficiently.

Choose concurrency approaches based on workload characteristics, resource requirements, and program behavior.