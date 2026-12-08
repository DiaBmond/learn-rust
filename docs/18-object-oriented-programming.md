# Chapter 18: Object-Oriented Programming Features of Rust

## Overview

Rust supports several features commonly associated with
object-oriented programming, including encapsulation,
abstraction, and polymorphism.

However, Rust does not support traditional class-based
inheritance. Instead, it provides structs, enums, traits,
trait objects, and ownership-based design patterns.

## 18.1 Characteristics of Object-Oriented Languages

### Objects

An object combines data and behavior.

Rust uses structs and enums to represent data and `impl`
blocks to define associated functions and methods.

```rust
struct User {
    name: String,
}

impl User {
    fn name(&self) -> &str {
        &self.name
    }
}
```

### Encapsulation

Encapsulation hides internal implementation details and
provides controlled access through a public API.

Rust supports encapsulation through its module system
and visibility rules.

```rust
pub struct AveragedCollection {
    list: Vec<i32>,
    average: f64,
}
```

The fields are private, preventing external code from
modifying them directly.

Public methods such as `add()`, `remove()`, and
`average()` provide controlled access to the collection.

The internal `update_average()` method recalculates
the cached average whenever the collection changes.

This helps maintain consistency between the stored
values and the cached average.

### Inheritance

Rust does not support traditional class-based inheritance.

Instead, traits provide shared behavior, and default
trait implementations allow code reuse.

Rust also supports composition by allowing types to
contain other types.

### Polymorphism

Polymorphism allows different types to be used through
a common abstraction.

Rust supports polymorphism through:

- Generics with trait bounds
- Trait objects

Generics normally use static dispatch, while trait
objects use dynamic dispatch.

## 18.2 Using Trait Objects That Allow for Values of
Different Types

### Trait Objects

A trait object allows different concrete types that
implement the same trait to be accessed through a
common interface.

Trait objects use the `dyn` keyword.

```rust
pub trait Draw {
    fn draw(&self);
}
```

A trait object can be stored behind a pointer:

```rust
Box<dyn Draw>
```

The concrete type does not need to be known by the
code using the trait object.

### Heterogeneous Collections

A collection of trait objects can contain values of
different concrete types.

```rust
pub struct Screen {
    pub components: Vec<Box<dyn Draw>>,
}

impl Screen {
    pub fn run(&self) {
        for component in self.components.iter() {
            component.draw();
        }
    }
}
```

Each component can have its own implementation of
the `Draw` trait.

For example:

```rust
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
```

Although `SelectBox` and `Button` are different types,
both can be stored in the same vector because they
implement `Draw`.

### Static Dispatch

Static dispatch determines which implementation to
call at compile time.

Rust uses monomorphization to generate specialized
code for concrete generic types.

```rust
pub struct Screen<T: Draw> {
    pub components: Vec<T>,
}
```

Each instance of this generic `Screen` uses a single
concrete component type.

### Dynamic Dispatch

Dynamic dispatch determines which method implementation
to call at runtime.

```rust
pub struct Screen {
    pub components: Vec<Box<dyn Draw>>,
}
```

A pointer to a trait object contains information used
to access the underlying value and its virtual method
table (vtable).

The vtable allows Rust to call the appropriate method
implementation at runtime.

Dynamic dispatch provides flexibility but introduces
some runtime overhead and can limit compiler
optimizations such as inlining.

### Static Dispatch vs. Dynamic Dispatch

| Feature | Static Dispatch | Dynamic Dispatch |
|---|---|---|
| Method resolution | Compile time | Runtime |
| Common mechanism | Generics | Trait objects |
| Concrete type | Known at compile time | Hidden behind a trait |
| Heterogeneous collection | Not directly with `Vec<T>` | Supported |
| Monomorphization | Yes | Not required for each concrete trait-object type |
| Runtime dispatch overhead | No | Yes |
| Flexibility | Compile-time abstraction | Runtime abstraction |

## 18.3 Implementing an Object-Oriented Design Pattern

### State Pattern

The State Pattern allows an object to change its
behavior according to its internal state.

Each state defines its own behavior and determines
which state transitions are allowed.

The blog post example uses three main states:

- Draft
- PendingReview
- Published

A post starts as a draft, must be reviewed, and can
only display its content after publication.

### Traditional State Pattern

The traditional implementation stores the current
state inside the `Post` struct.

```rust
pub struct Post {
    state: Option<Box<dyn State>>,
    content: String,
}
```

The `State` trait defines behavior shared by the
different state objects.

```rust
trait State {
    fn request_review(self: Box<Self>) -> Box<dyn State>;

    fn approve(self: Box<Self>) -> Box<dyn State>;

    fn reject(self: Box<Self>) -> Box<dyn State>;

    fn content<'a>(&self, _post: &'a Post) -> &'a str {
        ""
    }

    fn can_edit(&self) -> bool {
        false
    }
}
```

Each concrete state implements the behavior appropriate
for that state.

The `Post` struct delegates state-dependent operations
to its internal state object.

### State Transitions and Ownership

A state transition may consume the current state
object and return a new state object.

```rust
pub fn request_review(&mut self) {
    if let Some(s) = self.state.take() {
        self.state = Some(s.request_review());
    }
}
```

`Option::take()` moves the current state out of the
field and temporarily replaces it with `None`.

The returned state is then stored back inside `Post`.

This allows ownership of the boxed state to be
transferred without leaving the field uninitialized.

The temporary `None` value is an implementation detail,
not a business state of the blog post.

### Delegating Behavior to State Objects

The `Post` struct delegates content access to its
current state.

```rust
pub fn content(&self) -> &str {
    self.state.as_ref().unwrap().content(self)
}
```

The default implementation returns an empty string.

Only the `Published` state overrides this behavior
to return the actual post content.

```rust
fn content<'a>(&self, post: &'a Post) -> &'a str {
    &post.content
}
```

The explicit lifetime connects the returned reference
to the borrowed `Post`, rather than the state object.

### Traditional State Pattern Exercises

#### Exercise 1: Reject a Post

The `reject()` method allows a post in the
`PendingReview` state to return to `Draft`.

```rust
fn reject(self: Box<Self>) -> Box<dyn State> {
    Box::new(Draft {})
}
```

Rejecting a draft or published post has no effect.

The existing post content is preserved.

#### Exercise 2: Require Two Approvals

The `PendingReview` state stores an approval counter.

```rust
struct PendingReview {
    approvals: u32,
}
```

Each approval increments the counter.

```rust
fn approve(mut self: Box<Self>) -> Box<dyn State> {
    self.approvals += 1;

    if self.approvals >= 2 {
        Box::new(Published {})
    } else {
        self
    }
}
```

A post is published only after receiving two approvals.

Rejecting the post discards the current approval count.

Requesting another review starts with zero approvals.

#### Exercise 3: Allow Editing Only in Draft

The `State` trait provides a default `can_edit()`
implementation that returns `false`.

```rust
fn can_edit(&self) -> bool {
    false
}
```

The `Draft` state overrides this method.

```rust
fn can_edit(&self) -> bool {
    true
}
```

The `Post` struct remains responsible for modifying
its own content.

```rust
pub fn add_text(&mut self, text: &str) {
    if self.state.as_ref().unwrap().can_edit() {
        self.content.push_str(text);
    }
}
```

This separates the responsibility of determining
whether editing is allowed from the responsibility
of modifying the content.

### Traditional State Pattern Business Rules

| Operation | Draft | PendingReview | Published |
|---|---|---|---|
| Add text | Allowed | No effect | No effect |
| Request review | PendingReview | No effect | No effect |
| Approve | No effect | Published after two approvals | No effect |
| Reject | No effect | Draft | No effect |
| Read content | Empty string | Empty string | Actual content |

### Evaluating the Traditional State Pattern

Advantages:

- Encapsulates state transitions inside the object.
- Groups state-specific behavior into separate implementations.
- Provides a consistent public API.
- Allows new states and behaviors to be introduced.

Disadvantages:

- Invalid operations can still compile.
- State-dependent behavior is resolved at runtime.
- Adding states may require modifying existing transitions.
- Some implementations contain repetitive code.
- Trait objects introduce dynamic dispatch overhead.

## Encoding States and Behavior as Types

Rust can represent each state as a separate type instead
of storing state objects inside a single struct.

This approach is commonly known as the Typestate Pattern.

The initial implementation uses three types:

```rust
pub struct Post {
    content: String,
}

pub struct DraftPost {
    content: String,
}

pub struct PendingReviewPost {
    content: String,
}
```

The `Post` type represents a published post.

Each type exposes only the operations that are valid
for its corresponding state.

### Creating a Draft Post

```rust
impl Post {
    #[allow(clippy::new_ret_no_self)]
    pub fn new() -> DraftPost {
        DraftPost {
            content: String::new(),
        }
    }

    pub fn content(&self) -> &str {
        &self.content
    }
}
```

Although `new()` belongs to `Post`, it returns
a `DraftPost`.

The private content fields prevent external code
from directly constructing these structs.

The Clippy lint is explicitly allowed to preserve
the API used in the book.

### State-Specific Behavior

Only `DraftPost` provides the `add_text()` method.

```rust
impl DraftPost {
    pub fn add_text(&mut self, text: &str) {
        self.content.push_str(text);
    }

    pub fn request_review(self) -> PendingReviewPost {
        PendingReviewPost {
            content: self.content,
        }
    }
}
```

Calling `content()` on a draft post produces a
compile-time error because the method does not exist
on `DraftPost`.

### Ownership-Based State Transitions

State transition methods take ownership of `self`
and return a new type.

```rust
pub fn request_review(self) -> PendingReviewPost {
    PendingReviewPost {
        content: self.content,
    }
}
```

The original `DraftPost` is consumed, and its content
is moved into the new `PendingReviewPost`.

The original value can no longer be used.

Ownership prevents the caller from continuing to
modify a draft after requesting a review.

### Variable Shadowing

Variable shadowing allows the same variable name to
represent different types throughout the workflow.

```rust
let mut post = Post::new();

post.add_text("I ate a salad for lunch today");

let post = post.request_review();
let post = post.approve();

assert_eq!("I ate a salad for lunch today", post.content());
```

The variable name remains `post`, but each shadowing
declaration creates a new binding with a different type.

### Typestate Pattern Exercises

#### Exercise 1: Reject a Post

The `PendingReviewPost` type provides a `reject()`
method that consumes itself and returns a `DraftPost`.

```rust
pub fn reject(self) -> DraftPost {
    DraftPost {
        content: self.content,
    }
}
```

The returned draft can be edited again.

#### Exercise 2: Require Two Approvals

Instead of using an approval counter, an additional
type represents the first approval.

```rust
pub struct FirstApprovedPost {
    content: String,
}
```

The first approval transforms a `PendingReviewPost`
into a `FirstApprovedPost`.

```rust
impl PendingReviewPost {
    pub fn approve(self) -> FirstApprovedPost {
        FirstApprovedPost {
            content: self.content,
        }
    }

    pub fn reject(self) -> DraftPost {
        DraftPost {
            content: self.content,
        }
    }
}
```

The second approval transforms a `FirstApprovedPost`
into a published `Post`.

```rust
impl FirstApprovedPost {
    pub fn approve(self) -> Post {
        Post {
            content: self.content,
        }
    }

    pub fn reject(self) -> DraftPost {
        DraftPost {
            content: self.content,
        }
    }
}
```

No approval counter or runtime conditional check
is required.

Both review states support rejection.

Rejecting a post returns it to the draft state and
requires the approval process to start again.

#### Exercise 3: Allow Editing Only in Draft

This requirement is already enforced by the type system.

Only `DraftPost` defines the `add_text()` method.

Attempting to modify a post in any other state
produces a compile-time error.

No additional runtime condition is required.

### Typestate Workflow

```mermaid
stateDiagram-v2
    [*] --> DraftPost
    DraftPost --> PendingReviewPost: request_review()
    PendingReviewPost --> FirstApprovedPost: approve()
    FirstApprovedPost --> Post: approve()
    PendingReviewPost --> DraftPost: reject()
    FirstApprovedPost --> DraftPost: reject()
```

### Typestate Pattern Business Rules

| Method | DraftPost | PendingReviewPost | FirstApprovedPost | Post |
|---|---|---|---|---|
| add_text() | Allowed | Compile error | Compile error | Compile error |
| request_review() | Allowed | Compile error | Compile error | Compile error |
| approve() | Compile error | Allowed | Allowed | Compile error |
| reject() | Compile error | Allowed | Allowed | Compile error |
| content() | Compile error | Compile error | Compile error | Allowed |

### Evaluating the Typestate Pattern

Advantages:

- Invalid operations are prevented at compile time.
- Ownership enforces state transitions.
- Each type exposes only valid operations.
- No boxed state objects or dynamic dispatch are required.
- Business rules can be represented directly through types.

Disadvantages:

- State transitions are visible to callers.
- Callers must handle returned values with different types.
- Additional states may require additional types.
- Managing states that are only known at runtime can
  require additional abstractions.

## Traditional State Pattern vs. Typestate Pattern

| Feature | Traditional State Pattern | Typestate Pattern |
|---|---|---|
| State representation | Internal state objects | Separate types |
| State transition | Replace internal state | Consume and return a new type |
| Dispatch | Dynamic | Static |
| Invalid operation | Handled at runtime | Compile-time error |
| Public API | Single Post type | Multiple state types |
| Approval tracking | Runtime counter | Separate state type |
| Editing restriction | Runtime condition | Method availability |
| State encapsulation | Internal | Visible through types |
| Box<dyn State> | Required by this implementation | Not required |
| Option::take() | Required by this implementation | Not required |

Neither pattern is universally better.

The traditional State Pattern provides a consistent
interface and hides internal state transitions.

The Typestate Pattern uses Rust's ownership and type
system to prevent invalid operations before execution.

The appropriate design depends on the requirements
and trade-offs of the application.

## Exercises

Exercise directory:

`25_object_oriented_programming`

### Project Structure

```text
25_object_oriented_programming/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── main.rs
    ├── gui.rs
    ├── blog.rs
    └── blog_typed.rs
```

### Implementations

- `lib.rs`: Encapsulation using AveragedCollection.
- `gui.rs`: Runtime polymorphism using trait objects.
- `blog.rs`: Traditional State Pattern.
- `blog_typed.rs`: Typestate Pattern.
- `main.rs`: Examples demonstrating each implementation.

### Completed Exercises

- [x] Encapsulation using AveragedCollection
- [x] Runtime polymorphism using trait objects
- [x] Traditional State Pattern
- [x] Reject a post using the State Pattern
- [x] Require two approvals using the State Pattern
- [x] Restrict editing to draft using the State Pattern
- [x] Typestate Pattern
- [x] Reject a post using the Typestate Pattern
- [x] Require two approvals using the Typestate Pattern
- [x] Restrict editing to draft using the Typestate Pattern

### Expected Output

```text
=== Encapsulation ===
Average: 20
Average: 15

=== Trait Objects ===
Drawing SelectBox: ["Yes", "Maybe", "No"] (75x10)
Drawing Button: OK (50x10)

=== State Pattern ===
I ate a salad for lunch today. It was delicious!

=== Typestate Pattern ===
I ate a salad for lunch today. It was delicious!
```

## Key Takeaways

- Rust supports object-oriented features without
  traditional classes or class-based inheritance.
- Encapsulation protects internal implementation details.
- Traits define shared behavior.
- Trait objects enable runtime polymorphism.
- Generics normally use static dispatch.
- Trait objects use dynamic dispatch.
- The State Pattern encapsulates state-dependent behavior.
- The Typestate Pattern represents states through types.
- Ownership can enforce valid state transitions.
- Private fields and controlled constructors can prevent
  invalid object construction through the public API.
- Business rules can be enforced at compile time.
- Traditional object-oriented patterns are useful, but
  Rust-specific patterns may provide stronger guarantees.

## References

- [Chapter 18: Object-Oriented Programming Features of Rust](https://doc.rust-lang.org/book/ch18-00-oop.html)
- [18.1 Characteristics of Object-Oriented Languages](https://doc.rust-lang.org/book/ch18-01-what-is-oo.html)
- [18.2 Using Trait Objects That Allow for Values of Different Types](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)
- [18.3 Implementing an Object-Oriented Design Pattern](https://doc.rust-lang.org/book/ch18-03-oo-design-patterns.html)