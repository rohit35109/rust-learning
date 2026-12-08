# Ownership

[Back to Main Notes](base.md)

Notes from Rust Book Chapter 4 (ownership, references, slices).  
Hands-on code: [`src/ownership.rs`](../src/ownership.rs)

---

## 30-second summary

Rust manages memory with **ownership** rules checked at **compile time**.

- Each value has **one owner**.
- When the owner is done, Rust **drops** the value (frees heap data if needed).
- Assigning a `String` **moves** ownership (old name becomes invalid).
- Simple types like `i32` are **Copy** (both names stay valid).
- Need two independent `String`s? Use **`.clone()`** (can be expensive).
- Passing to a function uses the same rules: `String` **moves**, `u32` **copies**. You can **return** ownership, or **borrow** with `&` / `&mut`.
- A **slice** (`&str`, `&[T]`) is a borrowed view of part of data. It stays tied to the owner, so the compiler can stop stale / unsafe use.

JS comparison: JS uses a garbage collector later. Rust frees at a known time when the owner ends.

---

## 1. Why Ownership

Other languages often do one of these:

| Approach | Example |
|---|---|
| Garbage collector | JavaScript, Java |
| Manual free | C, older C++ style |
| Ownership rules | **Rust** |

In Rust:

- The compiler checks the rules.
- If rules break → program does not compile.
- The checker does not slow the running program.

---

## 2. Stack, Heap, Program memory

```text
┌─────────────────────────────┐
│ Program memory (static)     │  code + fixed data like "hello" literals
├─────────────────────────────┤
│ Stack                       │  fixed-size locals, function calls (LIFO)
├─────────────────────────────┤
│ Heap                        │  flexible size; allocate while program runs
└─────────────────────────────┘
```

| Area | Meaning | Example |
|---|---|---|
| **Stack** | Size known at compile time; fast; last in, first out | `i32`, `bool`, pointer/len/cap of a `String` |
| **Heap** | Size can grow; allocator finds space; follow a pointer | Text inside a `String` |
| **Program / static** | Baked into the program binary | Text of `"hello"` literal |

**Allocating** usually means: ask the heap for space. Pushing a simple value on the stack is not called allocating.

Stack is faster because data is close and size is known. Heap can be slower because the allocator searches and you follow pointers.

---

## 3. `"hello"` vs `String`

| Code | Type | Where is the text? | Can grow? |
|---|---|---|---|
| `let s = "hello";` | string literal, usually `&str` | Program / static memory | No |
| `let s = String::new();` | `String` (empty) | Heap-backed (grows when you add text) | Yes (if `mut`) |
| `let s = String::from("hello");` | `String` | Heap | Yes (if `mut`) |

A `String` on the stack holds roughly:

- pointer (to heap text)
- length (how many bytes used)
- capacity (how much heap space reserved)

```rust
let mut s = String::from("Hello");
s.push_str("Tom"); // grows / writes on the heap
```

`String::new()` and `String::from(...)` are the same type.  
`new` starts empty; `from` starts with text.

**Book note:** string **literals** are immutable.  
`String` can change when you use `mut` + methods like `push_str`.

---

## 4. Three ownership rules

1. Each value in Rust has an **owner**.
2. There can be only **one owner** at a time.
3. When the owner goes out of **scope**, the value is **dropped**.

---

## 5. Scope and `drop`

Scope = region where a name is valid (usually `{ ... }`).

Scope itself exists in many languages. What is special in Rust:

> When the **owner** leaves scope, Rust automatically calls **`drop`** and cleans up (for `String`, frees the heap).

```rust
{
    let s = String::from("hello");
    // use s
} // s goes out of scope → drop → heap freed
```

### Drop can happen before scope ends

If you replace a `String`, the old value is dropped immediately:

```rust
let mut s3 = String::from("Hello");
s3 = String::from("Rohit"); // old "Hello" is dropped now
println!("{s3}");           // prints Rohit
```

---

## 6. Move (`String`)

```rust
let s1 = String::from("Hello");
let s2 = s1;
// println!("{s1}"); // ERROR — s1 was moved
println!("{s2}");    // OK
```

What actually happens:

```text
Before:  s1 ──► "Hello" (heap)
After:   s1 (invalid)
         s2 ──► "Hello" (same heap, new owner)
```

- Heap text usually **stays in place**.
- Ownership of ptr / len / capacity moves to `s2`.
- `s1` is invalidated so only **one** `drop` will free that heap later.

Why? If both `s1` and `s2` owned the same heap, both would free it → memory bug.

In other languages this looks like a shallow copy. In Rust, because the old name is invalidated, it is called a **move**.

**Move of a `String` is cheap.** Rust does **not** deep-copy the heap automatically.

---

## 7. Copy (`i32`, `bool`, …)

Some types are **Copy**. Assignment copies the value. Both names stay valid.

```rust
let x = 5;
let y = x;
println!("{x} = {y}"); // both OK
```

Changing one does not change the other (with `mut`):

```rust
let mut x = 5;
let y = x;
x = 10;
// x is 10, y is still 5
```

### Types that are usually Copy

- integers (`u32`, `i32`, …)
- `bool`
- `f64` / `f32`
- `char`
- tuples **only if every part is Copy**

```rust
let t1 = (1, true);      // Copy — both parts Copy
let t2 = t1;             // both t1 and t2 OK

let t3 = (1, String::from("hi"));
let t4 = t3;             // MOVE — String is not Copy
// t3 is invalid
```

### Copy and Drop cannot mix

- Types that need special cleanup implement **Drop** (example: `String` frees heap).
- **Copy** means: duplicate freely; old and new both stay valid.
- If `String` were Copy, two owners could free the same heap twice.

Rule:

> If a type has `Drop` (or contains something with `Drop`), it cannot be `Copy`. Assignment **moves** instead.

You do not call `.copy()`. Copy happens automatically on assign for Copy types.

### JS note

JS **numbers** also copy on assign (like Rust `i32`).  
JS **objects** share a reference. That is closer to “two names, one value” — not the same as Rust move.

---

## 8. Clone

When you need a **second real copy** of heap data:

```rust
let mut c1 = String::from("Hello");
let c2 = c1.clone(); // deep copy of heap text
c1.push_str("World");
println!("{c1} and {c2}"); // HelloWorld and Hello
```

| | Move | Clone |
|---|---|---|
| Syntax | `let s2 = s1;` | `let s2 = s1.clone();` |
| Old name usable? | No | Yes |
| Heap | same data, new owner | second independent copy |
| Cost | cheap | can be expensive |

When you see `.clone()`, remember: this might be costly on purpose.

---

## 9. Ownership and functions

Passing a value into a function follows the same rules as assignment.

```rust
fn takes_ownership(some_string: String) {
    println!("{some_string}");
} // some_string dropped here

fn makes_copy(some_integer: u32) {
    println!("{some_integer}");
}

let z1 = String::from("This is my");
takes_ownership(z1);
// println!("{z1}"); // ERROR — moved into the function

let z2: u32 = 32;
makes_copy(z2);
println!("{z2}"); // OK — u32 is Copy
```

| Pass to function | What happens | Caller usable after? |
|---|---|---|
| `String` | **Move** into the function | No (unless returned) |
| `u32` / other Copy | **Copy** into the function | Yes |

### Return ownership

The function can give ownership back with `-> String` (or a tuple that includes the `String`):

```rust
fn change_and_give_ownership(some_string: String) -> String {
    let mut a = some_string;
    a.push_str(" World");
    a
}

let z3 = String::from("Rohit");
let z3 = change_and_give_ownership(z3); // ownership back
println!("{z3}"); // OK
```

Tuple pattern when you need the value and extra data:

```rust
fn calculate_length(s: String) -> (String, usize) {
    let length = s.len();
    (s, length) // return ownership of s too
}

let y1 = String::from("hello");
let (y1, _len) = calculate_length(y1);
```

This works, but returning the `String` every time only to keep using it is tedious.

### JS / Java contrast

In JS/Java, the outer variable usually stays usable after a call. For objects you share a reference; you do not “lose” the caller’s name. In Rust, passing a `String` **moves** ownership unless you borrow or return it.

---

## 10. References and borrowing

**Borrowing** = let a function use a value **without** taking ownership.

### Immutable reference `&`

```rust
fn calculate_length_withreference(some_string: &String) -> usize {
    // some_string.push_str("x"); // ERROR — immutable borrow cannot change
    some_string.len()
}

let y1 = String::from("hello");
let len1 = calculate_length_withreference(&y1);
println!("Length is {len1}");
println!("{y1}"); // OK — y1 still owns the String
```

| | Move into function | Borrow with `&` |
|---|---|---|
| Parameter | `s: String` | `s: &String` |
| Call | `foo(s)` | `foo(&s)` |
| Who owns? | Function (temporarily) | Caller still owns |
| Caller after call | Often invalid | Still valid |
| Drops the heap? | Function may drop if it keeps ownership | Reference does **not** drop |

- `&T` means: look / read, do not own.
- You **cannot** modify through an immutable reference.
- The owner stays valid while the borrow is active.

There is also a `*` **dereference** operator. Details come later in the Book.

### Mutable reference `&mut`

To change data through a borrow, use `&mut`:

```rust
fn change(s: &mut String) {
    s.push_str(" world");
}

let mut s = String::from("hello");
change(&mut s);
println!("{s}"); // hello world
```

Rules:

- The owner must be `mut` to create `&mut`.
- While one `&mut` exists, you generally cannot also have other `&` or another `&mut` to the same data.
- Many shared `&` at once is OK (read-only).

### Borrow rules (short)

| Allowed | Not allowed (at the same time) |
|---|---|
| Many `&T` | `&mut T` together with any `&T` or another `&mut T` |
| One `&mut T` | — |

This stops data races and use-after-change bugs at compile time.

---

## 11. Dangling references

A **dangling reference** points to memory that is already gone (dead).

In some pointer languages you can create this by mistake and crash later.  
Rust’s compiler **blocks** dangling references.

```rust
// fn dangling() -> &String {
//     let s = String::from("Hello");
//     &s  // ERROR — s is dropped at end of function
// }

fn no_dangling() -> String {
    let s = String::from("Hello");
    s // OK — move ownership out
}
```

```text
Bad:  return &local  → local dropped → reference would point nowhere
Good: return owned value → caller becomes the new owner
```

The compiler uses **lifetimes** to prove a reference does not outlive its data. Full lifetimes chapter comes later. For now: a reference must never outlive the value it points to.

---

## 12. Slices

### Motivation (why slices exist)

Returning only an **index** (`usize`) is not tied to the string:

```rust
// Bad design idea:
// first_word returns 5 for "hello world"
// then clear() empties the string
// the number 5 still exists — compiles, but meaning is gone (logic bug)
```

`clear()` empties the string (length → 0). It does not destroy the `String` variable like `drop` at end of scope. The stale index is still a valid `usize` — just useless.

A **slice** fixes this by returning a **borrow of the real text**, tied to the owner.

### What a slice is

A slice is a **view of part** of data. It does not cut/destroy the owner. It borrows a range.

```text
"hello world"
 [hello]        ← string slice (&str)
```

### String slices (`&str`)

```rust
let sl_ex2 = String::from("Rohit Dubey");
let rohit = &sl_ex2[0..5];  // "Rohit"
let dubey = &sl_ex2[6..11]; // "Dubey"
```

Range syntax:

| Syntax | Meaning |
|---|---|
| `0..5` | from 0 up to (not including) 5 |
| `..5` | same as `0..5` |
| `5..` | from 5 to the end |
| `..` | the whole thing |

```rust
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' { // space byte, not empty string
            return &s[0..i];
        }
    }
    &s[..]
}

let sl_ex1 = String::from("hello world");
let word = first_word(&sl_ex1);
// sl_ex1.clear(); // ERROR while word (a borrow) still exists
println!("{word}");
```

Because `word` borrows from `sl_ex1`, Rust stops `clear()` until that borrow ends.

**UTF-8 note:** string slice indexes must fall on **character boundaries**. Cutting in the middle of a multi-byte character panics.

### Prefer `&str` over `&String`

| Parameter | Accepts |
|---|---|
| `&String` | mostly only `&String` |
| `&str` | string literals `"..."`, `&str`, and `&String` (auto convert) |

```rust
first_word(&sl_ex1);       // &String → &str (deref coercion)
first_word("hello world"); // already &str
// first_word(sl_ex1.as_str()); // explicit alternative
```

Experienced Rust users often write APIs with `&str` because they are more flexible.

### How to know what a method returns

Read the **signature** (hover in the editor / docs):

| Return type | Meaning |
|---|---|
| `String`, `Vec<_>`, `i32` | owned (or Copy) |
| `&str`, `&[u8]`, `&String` | borrow |
| `(usize, &T)` from `enumerate` | index + reference to item |

Naming hints: `as_*` often borrows; `to_*` / `into_*` often create or take ownership.

### Array slices (`&[T]`)

Same idea for arrays:

```rust
let a = [1, 2, 3, 4, 5];
let sliced_array = &a[1..3]; // [2, 3]
assert_eq!(sliced_array, &[2, 3]); // panic if not equal
```

`assert_eq!` checks two values are equal. If not, the program panics. Useful in examples and tests.

---

## 13. Cheat sheet

| Situation | What happens | Old name usable? |
|---|---|---|
| `let y = x;` for `i32` / `bool` / … | **Copy** | Yes |
| `let s2 = s1;` for `String` | **Move** | No |
| `let s2 = s1.clone();` | **Clone** | Yes |
| Owner leaves `{ }` | **drop** | — |
| `s = String::from("new");` | old `String` **dropped** now | — |
| `(i32, bool)` assign | **Copy** | Yes |
| `(i32, String)` assign | **Move** | No |
| `foo(s)` with `s: String` | **Move** into function | No |
| `foo(n)` with `n: u32` | **Copy** into function | Yes |
| `let s = gives_back(s);` | **Move** in, **return** ownership | Yes (after assign) |
| `foo(&s)` | **Borrow** immutable | Yes |
| `foo(&mut s)` | **Borrow** mutable | Yes (owner must be `mut`) |
| Return `&local` | **Dangling** — compile error | — |
| `&s[0..5]` / `first_word` → `&str` | **Slice** borrow | Owner usable after borrow ends |
| `first_word(&my_string)` | `&String` → `&str` coercion | Yes |
| `&a[1..3]` | array slice `&[T]` | Yes |

### Decision line

```text
Needs Drop (cleanup)?     → cannot Copy → MOVE on assign / into function
Small, no Drop, Copy type? → COPY on assign / into function
Need two owned Strings?   → CLONE
Want function to read String but keep it?  → &  (or &str)
Want function to change String but keep it? → &mut
Need part of string/array safely?          → slice (&str / &[T])
Never return reference to a local value
```

---

## 14. Chapter status

Chapter 4 ownership path in the Book is covered here for your notes:

- Ownership, move, Copy, Clone
- Functions
- References (`&`, `&mut`), dangling blocked
- Slices

**Later (not required for this file yet):** full lifetimes chapter in more depth.

---

## Revision questions

1. What are the three ownership rules?
2. Where does `"hello"` text live vs `String::from("hello")` text?
3. Why does `let s2 = s1` make `s1` invalid for `String`?
4. Why can you still use `x` after `let y = x` for `i32`?
5. When is a tuple `Copy`?
6. Why can `Copy` and `Drop` not be used together?
7. What does `.clone()` do that a move does not?
8. When you write `s3 = String::from("Rohit")`, when is the old `"Hello"` freed?
9. After `takes_ownership(z1)` where `z1` is a `String`, can you print `z1`? Why?
10. After `makes_copy(z2)` where `z2` is `u32`, can you print `z2`? Why?
11. Why return `(String, usize)` from `calculate_length` instead of only `usize`?
12. What does `&y1` mean when calling `calculate_length_withreference(&y1)`?
13. Why is `push_str` not allowed on a parameter of type `&String`?
14. What is the difference between `&String` and `&mut String`?
15. Why is returning `&s` from a function that creates local `s` illegal?
16. Why is a `usize` index from `first_word` risky after `clear()`?
17. What does a string slice (`&str`) give you that an index does not?
18. Why prefer `fn first_word(s: &str)` over `fn first_word(s: &String)`?
19. What does `&a[1..3]` mean for an array?
20. How do you see whether a method returns a borrow or an owned value?

---

## Book + code

- Book: [What is Ownership?](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)
- Book: [References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)
- Book: [The Slice Type](https://doc.rust-lang.org/book/ch04-03-slices.html)
- Practice file: [`src/ownership.rs`](../src/ownership.rs)
