# Packages, Crates, and Modules

[Back to Main Notes](base.md)

Notes from Rust Book Chapter 7.  
Hands-on code: [`packagelearning`](../packagelearning)

---

## 30-second summary

- **Package** = a folder with `Cargo.toml`. Cargo builds this.
- **Crate** = one compile unit inside that package: `src/main.rs` (binary) or `src/lib.rs` (library).
- **Module** = a named group of code *inside* a crate (`mod garden`).
- **`mod`** declares the tree. **`pub`** opens the door. **`use`** shortens the path.
- Items are **private by default**. Children can see parent internals; parents cannot see child internals unless `pub`.
- Your repo has several packages (`guessing_game`, `packagelearning`). Each is independent until you later join them in a Cargo workspace.

JS / npm cheat:

| Rust | Closest JS idea |
|---|---|
| Package | a project folder + `package.json` |
| Crate | the thing that actually gets compiled |
| Module | a file / namespace inside that project |
| `pub` | `export` |
| `use` | `import` |

---

## 1. Package vs crate vs module

```text
packagelearning/          ← package (has Cargo.toml)
├── Cargo.toml
└── src/
    ├── main.rs           ← binary crate root
    ├── graden.rs         ← module
    └── graden/
        └── vegetables.rs ← nested module
```

- `cargo new` makes a **package**.
- If `src/main.rs` exists, the package has a **binary crate**.
- If `src/lib.rs` exists, the package has a **library crate**.
- A package can have at most one library crate, and zero or more binary crates.

Your current project is a **binary package**. `main` is the crate root.

---

## 2. Your working example

Your module is named `graden` in the files (same idea as `garden` in the book). The crate/package name is still `packagelearning`.

Current files:

```rust
// src/main.rs
use graden::vegetables::Asparagus;

fn main() {
    let plant = Asparagus {};
    println!("I am growing {plant:?}");
}
```

```rust
// src/graden.rs
pub mod vegetables;
```

```rust
// src/graden/vegetables.rs
#[derive(Debug)]
pub struct Asparagus {}
```

This does **not** compile yet. `cargo check` says:

```text
cannot find module or crate `graden`
help: to make use of source file src/graden.rs, use `mod graden` in this file
```

That error is the whole chapter in one line: **a file is not a module until the parent declares it**.

Fix in `main.rs`:

```rust
mod graden;
use graden::vegetables::Asparagus;
```

Read the working version as:

1. `main.rs` is the crate root. It does **not** automatically include other `.rs` files.
2. `mod graden;` tells Rust: load `src/graden.rs` as a child module of the crate.
3. `pub mod vegetables;` in `graden.rs` says: look for `graden/vegetables.rs`, and make that module public.
4. `pub struct Asparagus` makes the type usable from outside `vegetables`.
5. `use graden::vegetables::Asparagus;` lets `main` write `Asparagus` instead of the full path.

`{plant:?}` works because of `#[derive(Debug)]`.

Why `pub mod vegetables` and not just `mod vegetables`?  
`main` is outside `graden`. If `vegetables` is private, this path is blocked even if `Asparagus` itself is `pub`.

---

## 3. Module tree and privacy

A crate is a tree of modules:

```text
crate (main.rs)
└── garden
    └── vegetables
        └── Asparagus
```

Rules that matter:

- **`mod foo;`** = “this module has a child named `foo`”. It is not an import.
- **Private by default.** Functions, structs, enums, constants, and modules start private.
- **`pub`** makes an item visible to the parent module, and further if every step on the path is also `pub`.
- A **child** can use the parent’s private items.
- A **parent** cannot use a child’s private items.

Example:

```rust
mod garden {
    fn secret() {}          // private to garden

    pub mod vegetables {
        pub fn plant() {
            super::secret(); // child can call parent private fn
        }
    }
}

// garden::secret();          // error: private
// garden::vegetables::plant(); // ok only if garden is reachable and vegetables is pub
```

Privacy is about **who can name the item**, not about memory safety.

---

## 4. File layout (the confusing part)

`mod vegetables;` does **not** load a random file. Rust searches:

| You write | Rust looks for |
|---|---|
| `mod garden;` in `main.rs` / `lib.rs` | `src/garden.rs` **or** `src/garden/mod.rs` |
| `mod vegetables;` in `garden.rs` | `src/garden/vegetables.rs` **or** `src/garden/vegetables/mod.rs` |

Prefer the newer style:

```text
src/garden.rs
src/garden/vegetables.rs
```

Older style still works:

```text
src/garden/mod.rs
src/garden/vegetables.rs
```

Do not mix both styles for the same module.

Inline vs file:

```rust
// inline: module body lives in the same file
mod vegetables {
    pub struct Asparagus {}
}

// file: module body lives in vegetables.rs
mod vegetables;
```

Creating the file is not enough. The parent must declare `mod vegetables;`.

---

## 5. Paths

Paths use `::`, like `obj.prop` in JS, but for modules.

**Absolute path** (starts at crate root):

```rust
crate::garden::vegetables::Asparagus
```

**Relative path** (starts at the current module):

```rust
garden::vegetables::Asparagus   // from crate root / main.rs
vegetables::Asparagus           // from inside garden
```

**`super`** = parent module (like `../`):

```rust
super::secret();
```

In a binary crate, `main.rs` paths start from that crate root.  
External crates start with the crate name: `rand::...`, `std::io`.

---

## 6. `use`

`use` brings a path into scope so you can write the short name.

```rust
use crate::garden::vegetables::Asparagus;

let plant = Asparagus {};
```

Without `use`:

```rust
let plant = crate::garden::vegetables::Asparagus {};
```

Handy forms:

```rust
use std::collections::HashMap;           // one item
use std::{cmp::Ordering, io};            // nested list
use std::io::Result as IoResult;         // rename
use std::collections::*;                 // glob — use sparingly
```

Idiomatic habit:

- Functions: `use` the **parent module**, then call `module::function()`.
- Structs / enums / traits: `use` the **item itself**.

```rust
use std::fmt;
use std::io::Result;
```

`use` only affects the current module. It does not re-export unless you write `pub use`.

### `pub use` (re-export)

```rust
pub use crate::garden::vegetables::Asparagus;
```

Callers can then write `your_crate::Asparagus` instead of the long nested path. This is how libraries offer a clean public API while keeping files nested inside.

---

## 7. External crates

Same `use` idea, different crate root.

1. Add the crate in `Cargo.toml`:

```toml
[dependencies]
rand = "0.10.1"
```

2. Import from it:

```rust
use rand::Rng;
```

`std` is always available. You do not list it in `Cargo.toml`.

Your guessing game already did this with `rand`. `packagelearning` currently has an empty `[dependencies]` section.

---

## 8. 1-minute recap

1. **Package** = Cargo project. **Crate** = what rustc compiles. **Module** = code grouping inside a crate.
2. Files are not modules until some parent writes `mod name;`.
3. Nested module `vegetables` under `garden` lives in `garden/vegetables.rs`.
4. Everything is private until `pub`.
5. `crate::...` starts at the root. `super::...` goes one level up.
6. `use` is a shortcut, not a file load.
7. `pub use` shortens a public path for the outside world.

If you remember only one line:

> **`mod` declares, `pub` opens, `use` shortens.**

---

## Revision questions

1. What is the difference between a package and a crate?
2. Why does putting a new `.rs` file in `src/` not make Rust compile it?
3. Where does `mod vegetables;` look if it is written in `garden.rs`?
4. Why can a child module call a private function in its parent?
5. What does `use crate::garden::vegetables::Asparagus;` save you from writing?
6. What is the difference between `use` and `pub use`?

---

## Book + code

- Book: [Packages, Crates, and Modules](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)
- Book: [Defining Modules](https://doc.rust-lang.org/book/ch07-02-defining-modules-to-control-scope-and-privacy.html)
- Book: [Paths](https://doc.rust-lang.org/book/ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html)
- Book: [Bringing Paths into Scope with `use`](https://doc.rust-lang.org/book/ch07-04-bringing-paths-into-scope-with-the-use-keyword.html)
- Book: [Separating Modules into Different Files](https://doc.rust-lang.org/book/ch07-05-separating-modules-into-different-files.html)
- Practice crate: [`packagelearning`](../packagelearning)
