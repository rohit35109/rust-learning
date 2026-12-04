# Ownership (so far)

[Back to Main Notes](base.md)

Notes from Rust Book Chapter 4 (start).  
Hands-on code: [`src/ownership.rs`](../src/ownership.rs)

---

## 30-second summary

Rust manages memory with **ownership** rules checked at **compile time**.

- Each value has **one owner**.
- When the owner is done, Rust **drops** the value (frees heap data if needed).
- Assigning a `String` **moves** ownership (old name becomes invalid).
- Simple types like `i32` are **Copy** (both names stay valid).
- Need two independent `String`s? Use **`.clone()`** (can be expensive).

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

## 9. Cheat sheet

| Situation | What happens | Old name usable? |
|---|---|---|
| `let y = x;` for `i32` / `bool` / … | **Copy** | Yes |
| `let s2 = s1;` for `String` | **Move** | No |
| `let s2 = s1.clone();` | **Clone** | Yes |
| Owner leaves `{ }` | **drop** | — |
| `s = String::from("new");` | old `String` **dropped** now | — |
| `(i32, bool)` assign | **Copy** | Yes |
| `(i32, String)` assign | **Move** | No |

### Decision line

```text
Needs Drop (cleanup)?     → cannot Copy → MOVE on assign
Small, no Drop, Copy type? → COPY on assign
Need two owned Strings?   → CLONE
```

---

## 10. Not learned yet

Do not expect these in this file yet:

- References / borrowing (`&`, `&mut`)
- Ownership with function arguments and return values
- Slices

Those come next in the Book. Update this doc when you learn them.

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

---

## Book + code

- Book: [What is Ownership?](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)
- Practice file: [`src/ownership.rs`](../src/ownership.rs)
