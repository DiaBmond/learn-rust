# Chapter 19: Patterns and Matching

## Overview

Patterns are a special syntax in Rust for matching against the
structure of values, extracting data, and controlling program flow.

Patterns can consist of:

- Literals
- Named variables
- Structs
- Enums
- Tuples
- Arrays
- Wildcards
- Range patterns
- Nested patterns

Pattern matching works closely with Rust's type system,
ownership rules, and control flow constructs.

## 19.1 All the Places Patterns Can Be Used

Patterns are not limited to `match` expressions.

They can be used in several contexts throughout Rust.

### Match Arms

The general syntax of a match expression is:

```rust
match VALUE {
    PATTERN => EXPRESSION,
    PATTERN => EXPRESSION,
    PATTERN => EXPRESSION,
}
```

For example:

```rust
let x = Some(5);

match x {
    Some(i) => println!("{}", i + 1),
    None => println!("No value"),
}
```

A `match` expression must be exhaustive.

Rust selects the first arm whose pattern matches and whose
guard, if present, evaluates to `true`.

### Catch-All Patterns

A named catch-all pattern matches any remaining value and
creates a variable binding.

```rust
match number {
    1 => println!("One"),
    2 => println!("Two"),
    other => println!("Other number: {other}"),
}
```

The wildcard pattern `_` matches any value without creating
a variable binding.

```rust
match number {
    1 => println!("One"),
    2 => println!("Two"),
    _ => println!("Other number"),
}
```

### Let Statements

The general syntax of a `let` statement is:

```rust
let PATTERN = EXPRESSION;
```

Even a simple variable declaration uses a pattern.

```rust
let x = 5;
```

Here, `x` is a pattern that binds the value `5` to a variable.

Patterns can also destructure tuples.

```rust
let (x, y, z) = (1, 2, 3);
```

Individual elements can be ignored.

```rust
let (x, y, _) = (1, 2, 3);
let (x, ..) = (1, 2, 3);
```

### Patterns vs Expressions

A pattern describes the structure or values to match.

An expression evaluates to a value.

```rust
let x = 5 + 3;
```

- `x` is a pattern.
- `5 + 3` is an expression.
- The entire declaration is a `let` statement.

The same syntax can have different meanings depending on
whether it appears in a pattern or an expression.

```rust
let y = 10;

// Expression: construct an Option value.
let value = Some(y);

// Pattern: destructure an Option value.
if let Some(y) = value {
    println!("{y}");
}
```

### Conditional If Let Expressions

`if let` is useful when only one particular pattern needs
to be handled.

```rust
let favorite_color: Option<&str> = None;
let is_tuesday = false;
let age: Result<u8, _> = "34".parse();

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
```

Unlike `match`, `if let` does not require exhaustive handling
of every possible value.

### While Let Loops

A `while let` loop continues executing while a value matches
a pattern.

```rust
let (tx, rx) = std::sync::mpsc::channel();

let sender = std::thread::spawn(move || {
    for value in [1, 2, 3] {
        tx.send(value).unwrap();
    }
});

while let Ok(value) = rx.recv() {
    println!("{value}");
}

sender.join().unwrap();
```

The loop receives messages while `recv()` returns `Ok`.

It terminates when all senders have disconnected and all
remaining messages have been received.

### For Loops

The variable declaration in a `for` loop is also a pattern.

```rust
let values = ['a', 'b', 'c'];

for (index, value) in values.iter().enumerate() {
    println!("{value} is at index {index}");
}
```

The tuple returned by `enumerate()` is destructured into
`index` and `value`.

### Function Parameters

Function parameters can use patterns.

```rust
fn print_coordinates(&(x, y): &(i32, i32)) {
    println!("Current location: ({x}, {y})");
}

let point = (3, 5);

print_coordinates(&point);
```

The tuple reference is destructured directly in the function
parameter.

Because `i32` implements `Copy`, the coordinates are copied
into the bindings.

### Closure Parameters

Closure parameters can also use patterns.

```rust
let points = [(1, 2), (3, 4), (5, 6)];

points.iter().for_each(|&(x, y)| {
    println!("({x}, {y})");
});
```

### Pattern Contexts

| Context | Example |
|---|---|
| Match arm | `Some(x) => ...` |
| Let statement | `let (x, y) = point;` |
| If let | `if let Some(x) = value` |
| While let | `while let Ok(x) = rx.recv()` |
| For loop | `for (index, value) in iterator` |
| Function parameter | `fn foo((x, y): (i32, i32))` |
| Closure parameter | `\|(x, y)\| ...` |

## 19.2 Refutability

Patterns are classified as either irrefutable or refutable.

### Irrefutable Patterns

An irrefutable pattern matches every possible value of
the corresponding type.

```rust
let x = 5;

let (x, y) = (10, 20);
```

These patterns cannot fail to match.

### Refutable Patterns

A refutable pattern may fail to match a value.

```rust
Some(x)
```

This pattern matches `Some` but does not match `None`.

The following code does not compile:

```rust
let some_option_value = Some(5);

let Some(x) = some_option_value;
```

A regular `let` statement requires an irrefutable pattern.

The compiler reports error `E0005` because the pattern
does not handle the `None` variant.

### Handling Refutable Patterns with Let Else

A refutable pattern can be used with `let...else`.

```rust
fn print_option_value(value: Option<i32>) {
    let Some(x) = value else {
        println!("No value");
        return;
    };

    println!("Matched value: {x}");
}
```

The `else` branch must diverge, for example, by using
`return`, `break`, `continue`, or `panic!` where appropriate.

When the pattern matches, the binding remains available
in the surrounding scope after the statement.

### If Let vs Let Else

```rust
if let Some(x) = value {
    println!("{x}");
}
```

The binding `x` is available inside the successful branch.

```rust
let Some(x) = value else {
    return;
};

println!("{x}");
```

The binding `x` remains available after the `let...else`
statement.

A useful rule of thumb:

- `if let`: If the pattern matches, execute this block.
- `let...else`: The pattern must match to continue execution.

### Irrefutable Patterns in Conditional Constructs

Using an irrefutable pattern in a conditional pattern
construct is allowed but generally produces a warning.

```rust
let x = 5 else {
    return;
};
```

The pattern always matches, so the `else` branch is
unnecessary.

### Refutability by Context

| Context | Irrefutable | Refutable |
|---|---|---|
| Regular `let` | Yes | No |
| `let...else` | Yes, but warns | Yes |
| `if let` | Yes, but warns when unconditional | Yes |
| `while let` | Yes, but warns when unconditional | Yes |
| `for` | Yes | No |
| Function parameters | Yes | No |
| Closure parameters | Yes | No |
| Match arms | Yes | Yes |

### Refutability vs Exhaustiveness

Refutability describes whether an individual pattern
can fail to match.

Exhaustiveness describes whether a collection of match
arms covers every possible value.

```rust
match value {
    Some(x) => println!("{x}"),
    None => println!("No value"),
}
```

Both patterns are individually refutable, but together
they form an exhaustive match.

An exhaustive match does not necessarily require a
wildcard arm.

## 19.3 Pattern Syntax

Rust provides several forms of pattern syntax that can
be combined to express complex matching requirements.

### Matching Literals

Literal patterns match specific values.

```rust
let number = 1;

match number {
    1 => println!("One"),
    2 => println!("Two"),
    3 => println!("Three"),
    _ => println!("Something else"),
}
```

### Matching Named Variables

A named variable pattern creates a new binding.

```rust
let x = Some(5);
let y = 10;

match x {
    Some(50) => println!("Got 50"),
    Some(y) => println!("Matched, y = {y}"),
    _ => println!("Default case, x = {x:?}"),
}

println!("At the end: x = {x:?}, y = {y}");
```

Output:

```text
Matched, y = 5
At the end: x = Some(5), y = 10
```

The `y` inside `Some(y)` is a new variable binding.

It shadows the outer `y` rather than comparing against
its value.

The outer variable remains unchanged.

This is variable shadowing, not mutation.

### Matching Multiple Patterns

The `|` operator combines alternative patterns.

```rust
let number = 3;

match number {
    1 | 3 => println!("One or three"),
    2 => println!("Two"),
    _ => println!("Something else"),
}
```

An or-pattern matches when any of its alternatives
matches the value.

The pattern operator `|` is different from the Boolean
OR operator `||`.

### Matching Ranges of Values

The `..=` syntax matches an inclusive range.

```rust
let number = 5;

match number {
    1..=5 => println!("One through five"),
    _ => println!("Outside the range"),
}
```

Character ranges are also supported.

```rust
let letter = 'c';

match letter {
    'a'..='j' => println!("Early ASCII letter"),
    'k'..='z' => println!("Late ASCII letter"),
    _ => println!("Something else"),
}
```

Range patterns are supported for numeric and character
values.

The compiler rejects empty ranges such as `5..=1`.

### Destructuring Structs

Struct patterns extract individual fields.

```rust
struct Point {
    x: i32,
    y: i32,
}

let p = Point { x: 0, y: 7 };

let Point { x: a, y: b } = p;

assert_eq!(a, 0);
assert_eq!(b, 7);
```

The syntax `x: a` binds the value of field `x` to a new
variable named `a`.

### Struct Field Shorthand

When the field name and binding name are identical,
the pattern can be shortened.

```rust
let Point { x, y } = p;
```

This is equivalent to:

```rust
let Point { x: x, y: y } = p;
```

### Combining Destructuring and Literal Matching

A pattern can match specific field values while binding
other fields.

```rust
let p = Point { x: 0, y: 7 };

match p {
    Point { x: 0, y: 0 } => println!("At the origin"),
    Point { x, y: 0 } => println!("On the x axis at {x}"),
    Point { x: 0, y } => println!("On the y axis at {y}"),
    Point { x, y } => {
        println!("On neither axis: ({x}, {y})");
    }
}
```

Output:

```text
On the y axis at 7
```

Match arm order matters because Rust selects the first
matching arm.

The origin is checked first to distinguish it from
other points on the axes.

### Destructuring Enums

Enum patterns follow the structure of their variants.

```rust
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

let msg = Message::ChangeColor(0, 160, 255);

match msg {
    Message::Quit => {
        println!("Quit message");
    }
    Message::Move { x, y } => {
        println!("Move to ({x}, {y})");
    }
    Message::Write(text) => {
        println!("Text message: {text}");
    }
    Message::ChangeColor(r, g, b) => {
        println!("RGB: ({r}, {g}, {b})");
    }
}
```

| Variant kind | Pattern |
|---|---|
| Unit-like | `Message::Quit` |
| Struct-like | `Message::Move { x, y }` |
| Tuple-like | `Message::Write(text)` |
| Tuple-like | `Message::ChangeColor(r, g, b)` |

### Destructuring Nested Enums

Patterns can match and destructure nested values.

The `Message` enum can be refactored to support multiple
color representations.

```rust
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
```

A single match expression can inspect both enum levels.

```rust
let msg = Message::ChangeColor(Color::Hsv(0, 160, 255));

match msg {
    Message::ChangeColor(Color::Rgb(r, g, b)) => {
        println!("RGB: ({r}, {g}, {b})");
    }
    Message::ChangeColor(Color::Hsv(h, s, v)) => {
        println!("HSV: ({h}, {s}, {v})");
    }
    _ => (),
}
```

The nested pattern:

```rust
Message::ChangeColor(Color::Hsv(h, s, v))
```

performs three operations:

1. Matches the outer `Message::ChangeColor` variant.
2. Matches the inner `Color::Hsv` variant.
3. Binds the three inner values to `h`, `s`, and `v`.

Nested patterns avoid unnecessary nested match expressions.

### Destructuring Structs and Tuples

Different kinds of patterns can be combined.

```rust
let ((feet, inches), Point { x, y }) =
    ((3, 10), Point { x: 3, y: -10 });
```

The resulting bindings are:

| Binding | Value |
|---|---:|
| `feet` | 3 |
| `inches` | 10 |
| `x` | 3 |
| `y` | -10 |

Although the pattern is nested, it is still irrefutable
for the corresponding type.

Pattern complexity does not determine refutability.

## Ignoring Values in a Pattern

Rust provides several ways to ignore values or parts
of values.

### Ignoring an Entire Value with `_`

The wildcard pattern matches any value without creating
a binding.

```rust
fn print_y(_: i32, y: i32) {
    println!("Only using y: {y}");
}

print_y(3, 4);
```

This is useful when a function signature must contain
a parameter that the implementation does not need,
such as a method implementing a trait.

### Ignoring Parts of a Value

A wildcard can be nested inside another pattern.

```rust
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
```

Business rules:

| Current value | New value | Result |
|---|---|---|
| `Some(5)` | `Some(10)` | Keep `Some(5)` |
| `Some(5)` | `None` | Set to `None` |
| `None` | `Some(10)` | Set to `Some(10)` |
| `None` | `None` | Keep `None` |

The actual values inside `Some` are irrelevant to the
decision.

Multiple wildcard patterns can also be used within
a tuple.

```rust
let numbers = (2, 4, 8, 16, 32);

let (first, _, third, _, fifth) = numbers;

println!("{first}, {third}, {fifth}");
```

Output:

```text
2, 8, 32
```

### Underscore-Prefixed Variable Names

A variable name starting with `_` suppresses the
unused-variable warning.

```rust
let _unused = 5;
```

Unlike `_`, an underscore-prefixed variable still
creates a binding.

It follows the normal ownership, borrowing, and
copying rules.

### Wildcards and Ownership

The following code does not compile:

```rust
let s = Some(String::from("Hello!"));

if let Some(_s) = s {
    println!("Found a string");
}

println!("{s:?}");
```

The binding `_s` takes ownership of the inner `String`.

Because `String` does not implement `Copy`, the
original `Option` becomes partially moved.

The compiler reports error `E0382`.

Using a wildcard avoids creating a binding.

```rust
let s = Some(String::from("Hello!"));

if let Some(_) = s {
    println!("Found a string");
}

println!("{s:?}");
```

Output:

```text
Found a string
Some("Hello!")
```

The inner `String` is not moved because `_` does not
bind the value.

| Behavior | `_` | `_name` |
|---|---|---|
| Creates a binding | No | Yes |
| Can access the bound value | No | Yes |
| Suppresses unused-variable warnings | Yes | Yes |
| Can move ownership through binding | No | Yes |

The underscore prefix changes warning behavior,
not ownership behavior.

### Borrowing During Pattern Matching

Pattern matching can also borrow data rather than
take ownership.

```rust
let s = Some(String::from("Hello!"));

if let Some(text) = &s {
    println!("{text}");
}

println!("{s:?}");
```

Here, `text` has type `&String`.

The original `Option<String>` remains valid.

### Ignoring Remaining Parts with `..`

The rest pattern ignores all remaining parts that
are not explicitly matched.

```rust
struct Point {
    x: i32,
    y: i32,
    z: i32,
}

let origin = Point { x: 0, y: 0, z: 0 };

let Point { x, .. } = origin;

println!("{x}");
```

The fields `y` and `z` are ignored.

The rest pattern can also be used with tuples.

```rust
let numbers = (2, 4, 8, 16, 32);

let (first, .., last) = numbers;

println!("{first}, {last}");
```

Output:

```text
2, 32
```

Examples:

| Pattern | Bindings |
|---|---|
| `(first, ..)` | `first = 2` |
| `(.., last)` | `last = 32` |
| `(first, .., last)` | `first = 2`, `last = 32` |
| `(_, second, ..)` | `second = 4` |

### Ambiguous Rest Patterns

The rest pattern can only appear once per tuple pattern.

The following code does not compile:

```rust
let numbers = (2, 4, 8, 16, 32);

let (.., second, ..) = numbers;
```

The compiler cannot determine which tuple element
should be bound to `second`.

The variable name does not indicate its position.

The correct pattern is:

```rust
let (_, second, ..) = numbers;

println!("{second}");
```

## Adding Conditionals with Match Guards

A match guard is an additional Boolean condition
specified after a pattern.

```rust
PATTERN if CONDITION => EXPRESSION
```

An arm is selected only when its pattern matches
and its guard evaluates to `true`.

### Checking Even and Odd Numbers

```rust
let num = Some(4);

match num {
    Some(x) if x % 2 == 0 => {
        println!("The number {x} is even");
    }
    Some(x) => {
        println!("The number {x} is odd");
    }
    None => println!("No number"),
}
```

The guard can use bindings introduced by the pattern.

If the guard evaluates to `false`, Rust continues
checking subsequent arms.

### Match Guards and Variable Shadowing

Match guards can compare a pattern binding with
a variable from an outer scope.

```rust
let x = Some(5);
let y = 10;

match x {
    Some(50) => println!("Got 50"),
    Some(n) if n == y => println!("Matched, n = {n}"),
    _ => println!("Default case, x = {x:?}"),
}
```

Output:

```text
Default case, x = Some(5)
```

Unlike `Some(y)`, the pattern `Some(n)` does not
shadow the outer variable `y`.

The guard `if n == y` compares the two values.

| Syntax | Behavior |
|---|---|
| `Some(y)` | Creates a new binding named `y` |
| `Some(n) if n == y` | Compares the inner value with the outer `y` |

### Combining Or-Patterns with Match Guards

```rust
let x = 4;
let enabled = false;

match x {
    4 | 6 | 8 if enabled => println!("Yes"),
    _ => println!("No"),
}
```

The guard applies to the entire or-pattern.

Conceptually:

```text
(4 | 6 | 8) if enabled
```

It does not apply only to the last alternative.

### Match Guards and Exhaustiveness

Rust does not use guard conditions to establish
match exhaustiveness.

The following code does not compile:

```rust
let num = Some(4);

match num {
    Some(x) if x % 2 == 0 => println!("Even"),
    Some(x) if x % 2 != 0 => println!("Odd"),
    None => (),
}
```

Although every integer is either even or odd, the
compiler does not prove that these guard conditions
cover every possible integer.

The compiler reports error `E0004`.

An unguarded pattern can provide the required coverage.

```rust
match num {
    Some(x) if x % 2 == 0 => println!("Even"),
    Some(_) => println!("Odd"),
    None => (),
}
```

Rust still checks exhaustiveness when guards are
present, but guarded arms do not establish coverage.

### Match Guards vs Let Chains

Match guards are specific to match expressions.

Rust 1.88 introduced stable let chains in Rust
Edition 2024, allowing conditional pattern matching
with additional Boolean conditions.

```rust
let num = Some(4);

if let Some(x) = num && x % 2 == 0 {
    println!("{x} is even");
}
```

Let chains provide similar conditional behavior in
`if` and `while` expressions, but they are a different
language construct from match guards.

## Using `@` Bindings

The `@` operator allows a value to be tested against
a pattern and bound to a variable simultaneously.

```rust
BINDING @ PATTERN
```

For example:

```rust
enum Message {
    Hello { id: i32 },
}

let msg = Message::Hello { id: 5 };

match msg {
    Message::Hello { id: id @ 3..=7 } => {
        println!("Found an id in range: {id}");
    }
    Message::Hello { id: 10..=12 } => {
        println!("Found an id in another range");
    }
    Message::Hello { id } => {
        println!("Found some other id: {id}");
    }
}
```

Output:

```text
Found an id in range: 5
```

The pattern:

```rust
id: id @ 3..=7
```

contains:

- The struct-like variant field name: `id`.
- A new variable binding: `id`.
- A range pattern: `3..=7`.

The binding does not need to have the same name as
the field.

```rust
Message::Hello {
    id: matched_id @ 3..=7,
} => {
    println!("{matched_id}");
}
```

### Matching vs Binding

| Pattern | Tests the value | Creates a binding |
|---|---|---|
| `id: 3..=7` | Yes | No |
| `id` | No value restriction | Yes |
| `id: id @ 3..=7` | Yes | Yes |

### At Bindings vs Match Guards

Using a match guard:

```rust
match number {
    n if (3..=7).contains(&n) => println!("{n}"),
    _ => (),
}
```

Using an at binding:

```rust
match number {
    n @ 3..=7 => println!("{n}"),
    _ => (),
}
```

Both examples produce equivalent behavior for
integer values.

| Feature | At binding | Match guard |
|---|---|---|
| Matching mechanism | Pattern | Boolean condition |
| Creates a binding | Yes | Uses pattern bindings |
| Arbitrary calculations | No | Yes |
| Comparison with runtime variables | Not directly | Yes |
| Contributes to exhaustiveness | Yes, if unguarded | No |

Use `@` when a condition can be expressed naturally
as a pattern and the matched value is needed.

Use a match guard when additional calculations,
comparisons, or method calls are required.

## Pattern Syntax Reference

| Syntax | Description |
|---|---|
| `5` | Literal pattern |
| `x` | Named variable binding |
| `1 \| 3` | Or-pattern |
| `1..=5` | Inclusive range pattern |
| `(x, y)` | Tuple destructuring |
| `Point { x, y }` | Struct destructuring |
| `Point { x: a, y: b }` | Explicit field bindings |
| `Point { x, y: 0 }` | Destructuring with literal matching |
| `Some(x)` | Enum destructuring |
| `Some(Some(x))` | Nested pattern |
| `_` | Wildcard pattern |
| `Some(_)` | Nested wildcard |
| `_name` | Intentionally unused binding |
| `Point { x, .. }` | Struct rest pattern |
| `(first, .., last)` | Tuple rest pattern |
| `Some(x) if x > 5` | Match guard |
| `x @ 3..=7` | At binding |

## Practice Project

Directory:

```text
26_patterns_and_matching/
├── Cargo.toml
└── src/
    └── main.rs
```

The practice project organizes examples into individual
functions covering the major concepts in this chapter.

### Practice Functions

| Function | Purpose |
|---|---|
| `run_match_arms_example()` | Match arms and catch-all patterns |
| `run_let_statements_example()` | Variable and tuple bindings |
| `run_if_let_example()` | Conditional pattern matching |
| `run_while_let_example()` | Pattern-based message receiving |
| `run_for_loop_example()` | Iterator item destructuring |
| `run_function_parameters_example()` | Function parameter patterns |
| `run_closure_parameters_example()` | Closure parameter patterns |
| `run_refutability_example()` | Refutable and irrefutable patterns |
| `run_literal_and_variable_patterns_example()` | Literals and shadowing |
| `run_or_and_range_patterns_example()` | Alternative and range patterns |
| `run_destructuring_patterns_example()` | Struct and tuple destructuring |
| `run_nested_enum_patterns_example()` | Enum and nested enum patterns |
| `run_ignoring_values_example()` | Wildcards and rest patterns |
| `run_match_guards_example()` | Conditional match arms |
| `run_at_bindings_example()` | Simultaneous matching and binding |

### Practice Coverage

- [x] Match arms and catch-all patterns
- [x] Let statement patterns
- [x] Conditional if let expressions
- [x] While let loops
- [x] For loop patterns
- [x] Function and closure parameter patterns
- [x] Refutable and irrefutable patterns
- [x] Literal and named variable patterns
- [x] Variable shadowing
- [x] Or-patterns and range patterns
- [x] Struct and enum destructuring
- [x] Nested patterns
- [x] Wildcard and rest patterns
- [x] Underscore-prefixed bindings
- [x] Ownership during pattern matching
- [x] Match guards
- [x] At bindings

### Compiler Error Experiments

| Error | Cause |
|---|---|
| `E0005` | Refutable pattern in a regular let statement |
| `E0382` | Using a partially moved value |
| `E0004` | Non-exhaustive match with guarded arms |
| Multiple `..` patterns | Ambiguous tuple destructuring |

These examples are intended as temporary compiler
experiments rather than executable practice code.

### Running the Project

```bash
cd 26_patterns_and_matching

cargo fmt
cargo run
cargo clippy --all-targets -- -D warnings
```

## Key Takeaways

- Patterns describe the structure and values that
  should be matched.
- Patterns can destructure complex values and create
  variable bindings.
- Patterns are used in several Rust language constructs,
  not only match expressions.
- Irrefutable patterns always match, while refutable
  patterns may fail.
- Refutability and exhaustiveness are different concepts.
- Named variable patterns introduce new bindings rather
  than compare against existing variables.
- Pattern matching follows normal ownership and
  borrowing rules.
- Wildcards do not create bindings.
- Underscore-prefixed variables still create bindings.
- Rest patterns ignore remaining parts of a value.
- Match guards provide additional Boolean conditions.
- At bindings combine pattern matching with variable
  binding.
- Nested patterns allow complex data structures to be
  matched without deeply nested control flow.

Pattern matching is more than an alternative to a
traditional switch statement.

It integrates data structure matching, destructuring,
variable binding, ownership, and control flow into
a single language mechanism.

## References

- [Chapter 19: Patterns and Matching](https://doc.rust-lang.org/book/ch19-00-patterns.html)
- [19.1 All the Places Patterns Can Be Used](https://doc.rust-lang.org/book/ch19-01-all-the-places-for-patterns.html)
- [19.2 Refutability](https://doc.rust-lang.org/book/ch19-02-refutability.html)
- [19.3 Pattern Syntax](https://doc.rust-lang.org/book/ch19-03-pattern-syntax.html)