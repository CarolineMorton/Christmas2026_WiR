# Day 2: Nice, Naughty, and It's Complicated

_Topic: structs, enums, and your first crate_

## The story so far

_Previously: Pip knocked a mug of cocoa over the Big Book, and the Workshop is rebuilding its delivery system in Rust. Pip tidied up the letters._

With the letters tidied, it is time for the List.

Bramble, the elder elf who has looked after the Nice and Naughty List for longer than anyone can remember, unrolled their paper copy across three desks and a reindeer. It had two columns, **Nice** and **Naughty**, and two hundred years of very small handwriting.

"It started off very simple," said Bramble. "You're one or the other. But then life got complicated."

Juniper, the Head Elf of Deliveries, ran a finger down the page and stopped at a note squeezed into the margin: _bit their brother, but he started it._ Then another: _ate the advent calendar, but shared it with his sister._ Then a whole margin of them.

"It's not always simple," Juniper said. "We ended up creating a third column, **It's Complicated**."

"In Rust, we'd call this an _enum_. A child's behaviour is exactly one of these three things, never two, never none. And the complicated ones can carry their reason with them."

"And then what?" asked Pip.

"Then we need to `match` on it," said Juniper. "Luckily for us the compiler will make sure we cover every case."

## Today you'll learn

- How to add a crate to your project with `cargo add`
- How to define a **struct** and give it methods with `impl`
- How to read and use an **enum** whose variants carry data
- How to use `match`, and why it must cover every case
- How to turn your data into JSON with **serde**

## The pipeline

Each day builds a piece of the Workshop's new system. So far:

```text
letter  ──Day 1──▶  name and town  ──Day 2──▶  Child  ──▶  Gift
                                                 │
                                                 └──▶  JSON for the new system
```

On Day 1, Pip got a name and a town out of each letter. Today, those go into a proper `Child`, along with Bramble's verdict on how they've behaved. From a `Child` we can work out their gift, and save them as JSON. Every child gets a gift!

## Your first crate

Rust's standard library is deliberately small. For lots of everyday jobs, you use a **crate**: a package of Rust code that someone has shared on [crates.io](https://crates.io).

Today's crate is [serde](https://serde.rs), which almost every Rust project uses. Its name comes from **ser**ialize and **de**serialize: turning your data into a format like JSON, and back again. Serde does the general work, and a second crate, [serde_json](https://docs.rs/serde_json), knows about JSON in particular.

When you first run `cargo test -p day-02`, you'll get this:

```text
error[E0433]: cannot find module or crate `serde` in this scope
  --> day-02/tests/day_02.rs:20:20
   |
20 | fn can_be_saved<T: serde::Serialize>(_: &T) {}
   |                    ^^^^^ use of unresolved module or unlinked crate `serde`
   |
   = help: if you wanted to use a crate named `serde`, use `cargo add serde` to add it to your `Cargo.toml`
```

That's expected. The tests use serde, and your project doesn't have it yet. Add both crates from the top of the repo:

```sh
cargo add -p day-02 serde --features derive
cargo add -p day-02 serde_json
```

(If you're inside the `day-02` folder, you can leave out `-p day-02`.)

Then open `day-02/Cargo.toml`. `cargo add` has written a new `[dependencies]` section for you:

```toml
[dependencies]
serde = { version = "1.0.229", features = ["derive"] }
serde_json = "1.0.154"
```

Your version numbers may be a little different, and that's fine. `features = ["derive"]` switches on the part of serde that lets you write `#[derive(Serialize)]`, which you'll need below. This is called a feature flag.

Every crate on crates.io has its documentation on [docs.rs](https://docs.rs). Today you'll want:

- [serde.rs](https://serde.rs), serde's own guide. The [Using derive](https://serde.rs/derive.html) page is the one for today.
- [docs.rs/serde](https://docs.rs/serde)
- [docs.rs/serde_json](https://docs.rs/serde_json), and in particular [`serde_json::to_string`](https://docs.rs/serde_json/latest/serde_json/fn.to_string.html)

## Structs

A **struct** groups related values together under one name. Each value is a **field**, with a name and a type:

```rust
pub struct Reindeer {
    pub name: String,
    pub speed: u32,
}
```

`pub` means code outside this file (like the tests) can see it. You make a struct by filling in every field:

```rust
let dasher = Reindeer {
    name: "Dasher".to_string(),
    speed: 10,
};
println!("{} goes {}", dasher.name, dasher.speed);
```

You give a struct its own functions, called **methods**, in an `impl` block:

```rust
impl Reindeer {
    pub fn new(name: &str, speed: u32) -> Reindeer {
        Reindeer {
            name: name.to_string(),
            speed,          // short for `speed: speed`
        }
    }

    pub fn describe(&self) -> String {
        format!("{} goes {}", self.name, self.speed)
    }
}
```

- `new` doesn't take `self`, so you call it on the type: `Reindeer::new("Dasher", 10)`. Calling it `new` is just a convention.
- `describe` takes `&self`, which lets the method look at the reindeer it was called on. You call it with a dot: `dasher.describe()`. We'll look at what the `&` really means on Day 3.

Enums can have `impl` blocks too, which you'll use today for `describe`.

## Enums and `match`

Open `src/lib.rs`. The `Behaviour` enum is already written for you:

```rust
pub enum Behaviour {
    Nice,                            // no extra data
    Naughty,                         // no extra data
    Complicated { reason: String },  // carries a reason with it
}
```

A `Behaviour` is always **exactly one** of these. To find out which, and to get at the `reason`, use `match`:

```rust
match behaviour {
    Behaviour::Nice => { /* ... */ }
    Behaviour::Naughty => { /* ... */ }
    Behaviour::Complicated { reason } => { /* you can use `reason` here */ }
}
```

### Hints and Tips

- `match` is a keyword that lets you compare a value against a series of patterns and execute code based on which pattern matches. Every possible pattern must be covered, otherwise the code won't compile. You can find match in the standard Rust documentation.
- `serde` is a crate that helps with serializing and deserializing Rust data structures. You'll use it to turn your structs and enums into JSON and back. You will need to annotate your types with `#[derive(Serialize)]` to make them serializable.

```rust
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Reindeer {
    pub name: String,
    pub speed: u32,
}
```

- We get lots of useful functionality out of the box from the derived traits, such as `Debug`, `Clone`, and `PartialEq`, in addition to `Serialize` for JSON serialization. It is worth looking these up in the Rust documentation to understand what each one provides. Most of the time, you will get these out of the box.

## Tasks

Add serde and serde_json, then make the tests in `tests/day_02.rs` pass.

The `Child` struct in `src/lib.rs` starts empty. The tests will tell you what it needs. Each of the other functions has a `todo!()` and a doc comment saying what it's for.

When you're done, look at the JSON the tests expect for a Complicated child:

```json
{
  "name": "Kit",
  "town": "Leeds",
  "behaviour": {
    "Complicated": { "reason": "bit their brother, but he started it" }
  }
}
```

## Resources

- [The Rust Book, 5: Using Structs](https://doc.rust-lang.org/book/ch05-00-structs.html)
- [The Rust Book, 6: Enums and Pattern Matching](https://doc.rust-lang.org/book/ch06-00-enums.html)
- [The Cargo Book: `cargo add`](https://doc.rust-lang.org/cargo/commands/cargo-add.html)
- [serde.rs](https://serde.rs) and [docs.rs/serde_json](https://docs.rs/serde_json)
- [Rust by Example: match](https://doc.rust-lang.org/rust-by-example/flow_control/match.html)
- [How tests work](../day-01/README.md#how-tests-work), a refresher from Day 1
