# Enums, Option, and Match

[Back to Main Notes](base.md)

Notes from Rust Book Chapter 6.  
Hands-on code: [`src/enum_lecture.rs`](../src/enum_lecture.rs)

---

## 30-second summary

- **Enum** = value is **one of** a fixed set of variants (`V4` or `V6`).
- Each variant can also **carry different data**.
- Rust enums are richer than simple Java/TS enums — closer to a **tagged union**.
- **`impl`** on an enum only adds methods; it does not turn the enum into a struct.
- **`Option<T>`** = `Some(value)` or `None` — Rust’s safe replacement for null.
- **`match`** = check every case; each branch is an **arm**. Must be exhaustive.
- **`if let`** = short form when you care about **one** pattern (optional `else`).
- **`let ... else`** = unpack a pattern or **exit early** (often `return`).

---

## 1. Struct vs enum (clear difference)

| | **Struct** | **Enum** |
|---|---|---|
| Meaning | Fields that exist **together** | Value is **one choice** out of several |
| Example | `User { name, email }` always has both | `Message` is Quit **or** Write **or** Move |
| `impl` | Methods on that data shape | Methods on that “one of” value |

```text
Struct = bundle of fields together
Enum   = one option at a time (option may hold data)
impl   = behavior only — does not change struct vs enum
```

TS rough idea for a rich enum:

```ts
type Message =
  | { type: "Quit" }
  | { type: "Move"; x: number; y: number }
  | { type: "Write"; text: string };
```

---

## 2. Basic enum (variants only)

```rust
enum IpAddrKind {
    V4,
    V6,
}

let four = IpAddrKind::V4;
let six = IpAddrKind::V6;
route(IpAddrKind::V4);
```

Here you pick a **kind**, with no extra data inside the variant.

To print: `#[derive(Debug)]` then `println!("{six:?}")` — same idea as structs.

---

## 3. Enum + struct vs enum that holds data

### Struct + enum kind (more verbose)

```rust
struct IpAddr {
    kind: IpAddrKind,
    address: String,
}

let home = IpAddr {
    kind: IpAddrKind::V4,
    address: String::from("127.0.0.1"),
};
```

### Enum with data (more concise)

```rust
enum IpAddrKindV2 {
    V4(String),
    V6(String),
}

let home1 = IpAddrKindV2::V4(String::from("127.0.0.1"));
```

Calling `V4(...)` is like a constructor for that variant.

Different variants can hold **different shapes** of data:

```rust
enum IpAddrKindV3 {
    V4(u8, u8, u8, u8),
    V6(String),
}

let home3 = IpAddrKindV3::V4(127, 0, 0, 1);
```

Using std types:

```rust
use std::net::{Ipv4Addr, Ipv6Addr};

enum IpAddrKindV4 {
    V4(Ipv4Addr),
    V6(Ipv6Addr),
}

let home4 = IpAddrKindV4::V4(Ipv4Addr::new(127, 0, 0, 1));
// empty V4() is wrong — you must pass an Ipv4Addr
```

---

## 4. Message enum + `impl`

```rust
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

impl Message {
    fn call(&self) {}
}

let m = Message::Write(String::from("Hello"));
m.call();
```

Still an enum (one variant at a time). Methods work like on structs.

---

## 5. The null / billion-dollar mistake

Tony Hoare called inventing `null` a **billion-dollar mistake**:

1. `null` means “no value” but can sit where a real value was expected.
2. Types often do not force you to check.
3. Forgotten checks → crashes (`NullPointerException`, etc.).
4. Very common and costly in real systems.

### Rust’s answer: `Option<T>`

```rust
enum Option<T> {
    Some(T),
    None,
}

let some_number: Option<i32> = Some(5);
let absent_number: Option<i32> = None;
```

| Case | Meaning |
|---|---|
| `Some(value)` | value is present |
| `None` | value is absent |

The type itself says “maybe empty.” You must handle both cases (often with `match`).

---

## 6. `match` and arms

`match` = powerful control flow (like an exhaustive `switch`).  
Each `pattern => code` is an **arm**.

```rust
fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("State quarter from {:?}!", state);
            25
        }
    }
}
```

### Important: pattern must match how the variant is defined

```rust
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState), // carries data
}

Coin::Quarter(UsState::Alaska)  // create
Coin::Quarter(state) => ...    // match — bind the inner data
// Coin::Quarter => ...        // ERROR — definition has data; pattern must too
```

IDE message like **“`Coin::Quarter` defined here”** usually means: look at the definition — your match arm does not match it (e.g. missing `(state)`).

---

## 7. `match` with `Option`

```rust
fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}

match plus_one(Some(12)) {
    Some(i) => println!("The value that matched is {i}"),
    None => println!("The value is absent"),
}
```

Common mistake:

```rust
plus_one(12)       // ERROR — 12 is i32, not Option<i32>
plus_one(Some(12)) // OK
plus_one(None)     // OK
```

### Catch-all `_`

When you do not care about every variant by name:

```rust
match coin {
    Coin::Quarter(state) => { /* ... */ 25 },
    _ => 0, // everything else
}
```

---

## 8. `if let` — when you care about one pattern

Full `match` with an empty `_` arm is noisy:

```rust
let config_max = Some(3u8);
match config_max {
    Some(m) => println!("{m}"),
    _ => (), // doing nothing — boilerplate
}
```

Shorter with **`if let`**:

```rust
if let Some(m) = config_max {
    println!("This is if let val {m}");
}
// runs only when the pattern matches
```

Trade-off: `match` forces you to think about all cases.  
`if let` is nicer when you only care about **one** happy pattern.

### `if let` … `else`

Same idea as match with one special case + “everything else”:

```rust
let mut count = 0;
let coin = Coin::Quarter(UsState::Alabama);

if let Coin::Quarter(ref state) = coin {
    println!("If let variant of State quarter from {state:?}");
} else {
    count += 1;
}
```

Same as:

```rust
match coin {
    Coin::Quarter(ref state) => println!("... {state:?}"),
    _ => count += 1,
}
```

### `ref` in patterns (short note)

| Situation | How you borrow |
|---|---|
| Variables / arguments | `&var` |
| Inside a match / `if let` pattern | `ref name` |

`ref state` borrows the inner value so you do not **move** it out of `coin`.  
That matters if you use `coin` again afterward.

(You can also `match &coin { ... }` as another way to avoid moves.)

---

## 9. `let ... else` — unpack or exit early

When the “else” path should **leave the function** (often `return None`), `let ... else` is clearer than nested `if let`.

```rust
fn describe_state_quarter(coin: &Coin) -> Option<String> {
    // If coin is not Quarter, return None immediately
    let Coin::Quarter(state) = coin else {
        return None;
    };

    if state.existed_in(1990) {
        Some(format!("{state:?} is pretty old, for America!"))
    } else {
        Some(format!("{state:?} is relatively new."))
    }
}
```

Compared to older style:

```rust
let state = if let Coin::Quarter(state) = coin {
    state
} else {
    return None; // one branch value, other branch return — awkward
};
```

`let PATTERN = EXPR else { /* must diverge: return / break / panic */ };`  
On success, bindings from the pattern (like `state`) are available below.

---

## 10. When to use which

| Tool | Best when |
|---|---|
| `match` | Many cases, or you want exhaustive handling |
| `if let` | One pattern matters; rest ignore or simple `else` |
| `let ... else` | Must have one pattern, or **exit early** |

---

## 11. Cheat sheet

| Topic | Remember |
|---|---|
| Enum | One of several variants |
| Variant with data | `V4(String)`, `Quarter(UsState)` |
| Struct vs enum | Together vs one-of |
| `impl` on enum | Methods only |
| Print enum | `#[derive(Debug)]` + `{:?}` |
| Null problem | Hidden “nothing” in normal types |
| `Option` | `Some(T)` or `None` |
| `match` | Exhaustive; each branch = arm |
| `_` | Catch-all arm |
| Match data variant | `Quarter(state) => ...` |
| Call `plus_one` | Pass `Some(n)` or `None`, not bare `n` |
| `if let` | One-pattern shortcut |
| `if let` / `else` | One pattern + otherwise |
| `let ... else` | Unpack or return/break early |
| `ref` in pattern | Borrow while unpacking (like `&` for params) |

---

## Revision questions

1. What is the main difference between a struct and an enum?
2. Does `impl` on an enum make it a struct?
3. Why can `V4` hold `(u8,u8,u8,u8)` while `V6` holds `String`?
4. How do you create `IpAddrKindV4::V4` with the standard library type?
5. What are the two variants of `Option<T>`?
6. What was the “billion-dollar mistake”?
7. What is a match **arm**?
8. Why is `Coin::Quarter => 25` wrong if `Quarter(UsState)`?
9. Why is `plus_one(12)` a type error?
10. When is `if let` better than a full `match`?
11. What does `if let ... else` replace?
12. What does `let Coin::Quarter(state) = coin else { return None };` do?
13. Why use `ref state` in a pattern if you still need `coin` later?

---

## Book + code

- Book: [Enums and Pattern Matching](https://doc.rust-lang.org/book/ch06-00-enums.html)
- Book: [Defining an Enum](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html)
- Book: [The match Control Flow Construct](https://doc.rust-lang.org/book/ch06-02-match.html)
- Book: [Concise Control Flow with if let and let...else](https://doc.rust-lang.org/book/ch06-03-if-let.html)
- Practice file: [`src/enum_lecture.rs`](../src/enum_lecture.rs)
