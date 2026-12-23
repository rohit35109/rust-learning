# Structs

[Back to Main Notes](base.md)

Notes from Rust Book Chapter 5.  
Hands-on code: [`src/struct_class.rs`](../src/struct_class.rs)

---

## 30-second summary

A **struct** groups related data into one named type (like a simple data object / class fields).

- Not an interface (that is closer to **trait**, later).
- Not an abstract class — you create real instances with real values.
- Field order does not matter when you build it — you use **field names**.
- Prefer owning data with `String` (references need lifetimes later).
- Methods live in `impl` blocks; associated functions use `Type::name()` with no `self`.

---

## 1. What a struct is (and is not)

| Concept | Closer to | Holds real values? |
|---|---|---|
| Rust `struct` | TS/JS object or class **data** | Yes |
| TS `interface` / Rust `trait` | Contract / checklist | No |

```rust
struct User {
    username: String,
    email: String,
    is_active: bool,
    sign_in_count: u64,
}

let user = User {
    username: String::from("Rohit Dubey"),
    email: String::from("rkd35109@gmail.com"),
    is_active: true,
    sign_in_count: 40,
};
```

- `struct User { ... }` = the **type** (shape)
- `let user = User { ... }` = one **instance** with data

Structs are like tuples (group related values), but with **named fields** and more features.

---

## 2. Create, read, update fields

### Create

Field order in the literal does not matter. Names matter.

### Read / print fields

```rust
println!("User: {}, email: {}", user.username, user.email);
```

No need for extra `{ user.username }` blocks. One `{}` per value, then list the fields.

Named style (optional):

```rust
println!("{name}, {email}", name = user.username, email = user.email);
```

Note: using `user.username` as a `String` by value in some places can **move** the field. `println!` usually borrows for display.

### Change a field

Owner must be `mut`:

```rust
let mut user = User { /* ... */ };
user.email = String::from("new@gmail.com");
```

---

## 3. Field init shorthand

If parameter name = field name, write the name once:

```rust
fn build_user(email: String, username: String) -> User {
    User {
        email,      // same as email: email
        username,   // same as username: username
        is_active: false,
        sign_in_count: 12323,
    }
}
```

---

## 4. Struct update syntax `..`

Copy/move remaining fields from another instance:

```rust
let user3 = User {
    email: String::from("new2@gmail.com"),
    ..new_user
};
```

- Fields you set explicitly use your new values.
- Other fields come from `new_user`.
- `String` fields are **moved**; `bool` / `u64` are **copied**.
- After this, do not use `new_user` if non-Copy fields were moved.
- Ownership moves to `user3`; heap is dropped later when `user3` ends — not a double-free.

Manual version without `..`:

```rust
let user2 = User {
    email: String::from("new@gmail.com"),
    username: user.username,      // move
    sign_in_count: user.sign_in_count, // copy
    is_active: user.is_active,    // copy
};
```

---

## 5. Why prefer `String` over `&str` in structs (for now)

| Field type | Meaning |
|---|---|
| `String` | Struct **owns** the text for as long as it lives |
| `&str` | Borrow — needs **lifetimes**; without them, **compile error** (not a runtime panic) |

For Chapter 5, keep owned `String` fields.

---

## 6. Three kinds of structs

### Classic (named fields)

```rust
struct User { username: String, email: String, /* ... */ }
```

### Tuple struct

```rust
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);

let black = Color(0, 0, 0);
let origin = Point(0, 0, 0);
println!("{}", black.0); // access by index
let Point(x, y, z) = origin; // destructure — must name the type
```

Important: `Color` and `Point` are **different types**, even if both hold three `i32`s.  
A function that takes `Color` will not accept `Point`.

### Unit-like struct

```rust
struct AlwaysEqual;
let subject = AlwaysEqual;
```

- No fields, no data inside.
- Used as a **type / marker / tag**.
- Useful later with **traits**.
- Not for storing username/email values.

---

## 7. Why use a struct? (Rectangle example)

| Version | Approach | Problem |
|---|---|---|
| v0 | `area(width, height)` | Two separate values; relation is unclear |
| v1 | `area((w, h))` tuple | Related, but `.0` / `.1` are unclear |
| v2 | `area(&Rectangle)` | Clear names: `width`, `height` |

Structs make related data one unit and keep meaning clear.

---

## 8. Debug printing: `Debug`, `{:?}`, `dbg!`

By default, `println!("{}", rect)` does not work for your struct.  
Add:

```rust
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}
```

| Tool | Use |
|---|---|
| `println!("{rect:?}")` | Debug format |
| `println!("{rect:#?}")` | Pretty multi-line debug |
| `dbg!(&rect)` | Debug helper: prints file/line to **stderr**, returns the value |

```rust
let scale = 2;
let rect = Rectangle {
    width: dbg!(scale * 30), // prints and still assigns 60
    height: 50,
};
dbg!(&rect); // borrow so rect is still usable
```

These are **developer debugging** tools, not normal user-facing production messages.  
(`stdout` = normal prints; `stderr` = where `dbg!` often goes.)

Later: `Display` for nice user-facing text.

---

## 9. Methods (`impl` + `self`)

Methods are functions tied to a type, defined in an `impl` block.

```rust
impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn width(&self) -> bool {
        self.width > 0
    }

    fn can_hold(&self, another: &Rectangle) -> bool {
        self.width > another.width && self.height > another.height
    }
}

let ret = Rectangle { width: 30, height: 40 };
ret.area();           // method call
ret.can_hold(&ret3);  // &self + another borrow parameter
```

| Receiver | Meaning |
|---|---|
| `&self` | read the instance (borrow) |
| `&mut self` | change the instance |
| `self` | take ownership of the instance |

A method can share a name with a field (`width()` method vs `width` field). Call with `()` for the method.

You can have **multiple `impl` blocks** for the same struct.

### Dot operator (no `->`)

In C/C++: `.` on values, `->` on pointers.  
In Rust: only `.` — the compiler auto-references / auto-dereferences for method calls.

```rust
ret.area();       // Rust borrows automatically if needed
(&ret).area();    // also works; rarely needed
```

(Do not confuse this with the `?` operator — that is for `Result` / `Option` later.)

---

## 10. Associated functions (`Type::name`)

No `self`. Called with `::`. Often used as constructors.

```rust
impl Rectangle {
    fn square(size: u32) -> Self {
        Self { width: size, height: size }
    }
}

let sq = Rectangle::square(32);
sq.area(); // method on the instance
```

| | Method | Associated function |
|---|---|---|
| Has `self`? | Yes | No |
| Call | `sq.area()` | `Rectangle::square(32)` |
| Needs instance first? | Yes | No |

`Self` means the type in the `impl` (`Rectangle` here).  
JS rough idea: associated function ≈ static method.

---

## 11. Cheat sheet

| Topic | Remember |
|---|---|
| Struct vs interface | Struct holds data; trait ≈ interface (later) |
| Field order | Names matter, order in literal does not |
| `mut` | Needed to change fields |
| Init shorthand | `email` means `email: email` |
| `..other` | Fill rest from `other` (moves non-Copy fields) |
| `String` in struct | Owns data; `&str` needs lifetimes |
| Tuple struct | Own type; access `.0`; destructure `let Point(x,y,z)` |
| Unit struct | No fields; marker type |
| `#[derive(Debug)]` | Enables `{:?}` / `dbg!` |
| Method | `impl` + `self`; call with `.` |
| Associated fn | No `self`; call with `Type::` |

---

## Revision questions

1. Is a struct more like a TS interface or a data object/class?
2. Why use field names instead of tuple indexes for a rectangle?
3. What does field init shorthand do?
4. After `User { email: ..., ..new_user }`, can you still fully use `new_user`? Why?
5. Why prefer `String` over `&str` in struct fields for now?
6. Why can’t you pass a `Point` to a function that wants `Color`?
7. What is a unit-like struct used for?
8. What does `#[derive(Debug)]` unlock?
9. Difference between `println!("{r:?}")` and `dbg!(&r)`?
10. What is the difference between `area(&self)` and `square(size: u32)`?
11. How do you call each of those?
12. Why does Rust not need `->` like C++ for method calls on references?

---

## Book + code

- Book: [Defining and Instantiating Structs](https://doc.rust-lang.org/book/ch05-01-defining-structs.html)
- Book: [Example Program Using Structs](https://doc.rust-lang.org/book/ch05-02-example-structs.html)
- Book: [Method Syntax](https://doc.rust-lang.org/book/ch05-03-method-syntax.html)
- Practice file: [`src/struct_class.rs`](../src/struct_class.rs)
