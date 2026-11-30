# Day 5: The Missing Chimney

_Topic: `Option`, and loading data from a file_

## The story so far

_Previously: the Workshop is rebuilding its cocoa-soaked delivery system in Rust. The sleigh is loaded, heaviest presents first, and Clementine is ready to go._

The Big Book had always said the same thing about every home: _down the chimney_. Bramble, the elder elf, had never questioned it.

Then Pip found two old records in the back of the filing cabinet. One was Santa's Reference Book of Addresses. The other was the Chimney Record, and half of its width column was blank.

"Does blank mean there's no chimney?" asked Pip. "Or that someone forgot to measure it?"

"In the Big Book, you'd never know," said Juniper. "In Rust, you always do. Either there's `Some` chimney or there's `None`, so nobody has to guess what a blank means."

Bramble peered over Pip's shoulder. "And if there's no chimney?"

"Then we use the front door," said Juniper. "Same if the chimney's too narrow for the present. But the compiler won't let us forget to decide."

## Today you'll learn

- What `Option` is, and why Rust has it instead of `null`
- How to handle `Some` and `None` with `match`, including **match guards**
- How to find the methods you need in `Option`'s docs
- How to read the docs for a crate you haven't used before
- How to load data from a CSV file with the [csv](https://docs.rs/csv) crate and serde

## The pipeline

```text
… ──Day 4──▶ loaded sleigh ──Day 5──▶ find the address ──▶ check the chimney ──▶ chimney or front door? ──▶ delivery plan (JSON)
                                            │
                                            └──▶ no address: can't deliver
```

Every present on the sleigh is for a child, and every child has a name and a town. Today Pip looks each child up in Santa's Reference Book of Addresses, checks the Chimney Record for that address, and decides how each present gets in. The finished plan is saved as JSON.

Gifts have grown a `width_cm` too, next to Day 4's `weight_kg`. A present is only as wide as its gift, and `Present::weight` from Day 4 is already written for you. Write `Present::width` the same way, and use it whenever you need to know how wide a present is.

## The data

Open the `data/` folder in this day's directory. There are two CSV files:

**`santa_reference_book_of_addresses.csv`**

```csv
name,town,address
Zoë May,Tromsø,1 Fjord Road
Ada,Leeds,4 Holly Lane
Sam,Leeds,7 Holly Lane
Sam,Bury,2 Mill Street
...
```

There are two children called Sam, in different towns, so the name **and** the town both have to match.

**`chimney_record.csv`**

```csv
address,chimney_width_cm
1 Fjord Road,40
4 Holly Lane,
7 Holly Lane,20
...
```

4 Holly Lane has an empty width because that home has no chimney. Some addresses, like Kit's at 9 Holly Lane, aren't in the Chimney Record at all.

## `Option`

In many languages, a value that might be missing is `null` (or `None`, or `nil`). The trouble is that _any_ value might be `null`, and if you forget to check, your program crashes.

Rust doesn't have `null`. Instead, when something might be missing, its type says so:

```rust
pub enum Option<T> {
    Some(T),   // there is a value, and here it is
    None,      // there isn't one
}
```

`Option` is an enum, like Day 2's `Behaviour`. An `Option<u32>` is either `Some(40)` or `None`, whereas a plain `u32` always has a value. The type tells you whether you need to check, and the compiler makes sure you do. It is worth having a play around with this in the Rust playground to get a feel for it before you start writing your own code.

You've probably already met `Option` without its name. On Day 1, `rsplit_once` and `strip_prefix` both gave back an `Option`, and you used `if let Some(...)` to handle it.

## Handling an `Option`

You can use `match`, as on Day 2, and you have to handle both cases:

```rust
match chimney_width {
    Some(width) => println!("The chimney is {width} cm wide"),
    None => println!("No chimney here"),
}
```

You can also put an `if` after a pattern, called a **match guard**, so the arm only matches when the condition is true as well:

```rust
match chimney_width {
    Some(width) if width >= 50 => "a big chimney",
    Some(_) => "a small chimney",     // `_` means "there's something, but I don't need it"
    None => "no chimney",
}
```

Rust checks the arms from top to bottom, and the first one that fits wins.

`Option` also has lots of methods, and some share their names with Day 4's iterator methods, because you can think of an `Option` as a list holding either one thing or nothing. Have a look through the [`Option` docs](https://doc.rust-lang.org/std/option/enum.Option.html) before you start.

### Why not `.unwrap()`?

`.unwrap()` gets the value out of a `Some` and **crashes your program** if it's `None`, which skips the decision `Option` is there to make you take. Today, use `match` or one of `Option`'s other methods instead. In production code we try not to use `unwrap()` at all, because it can panic at runtime.

## Reading a crate's docs: loading a CSV file

Today you'll load the two data files yourself with [csv](https://docs.rs/csv), a crate you haven't used before, and part of the challenge is working out how from its documentation.

First, add the crate:

```sh
cargo add -p day-05 csv
```

(`serde` and `serde_json` are already in this day's `Cargo.toml`. Have a look!)

Then read the docs, starting with these:

- The [front page of docs.rs/csv](https://docs.rs/csv) has short examples. Look for the one that uses **serde**.
- The [csv tutorial](https://docs.rs/csv/latest/csv/tutorial/index.html) goes through everything step by step. The section on [reading with Serde](https://docs.rs/csv/latest/csv/tutorial/index.html#reading-with-serde) is the one you want.
- [`csv::Reader`](https://docs.rs/csv/latest/csv/struct.Reader.html) lists every way to make a reader, and the [`deserialize`](https://docs.rs/csv/latest/csv/struct.Reader.html#method.deserialize) method.

On Day 2 you used serde's `Serialize` to turn a struct _into_ JSON. Reading a CSV row _into_ a struct is the other direction: `Deserialize`. Serde matches each column in the header to the field with the same name, and if the `chimney_width_cm` field is empty, it fills in `None`.

## Tasks

Add the csv crate, then make the tests in `tests/day_05.rs` pass. Each function in `src/lib.rs` has a `todo!()` and a doc comment saying what it's for.

When you're done, look at the JSON the last test expects (spread out here so it's easier to read):

```json
[
  {
    "child": "Zoë May",
    "gift": "Teddy",
    "address": "1 Fjord Road",
    "route": "Chimney"
  },
  {
    "child": "Ada",
    "gift": "Book",
    "address": "4 Holly Lane",
    "route": "FrontDoor"
  }
]
```

Maya's present isn't there because she isn't in the reference book, so `plan_delivery` gave back `None` and her present was left out.

## Resources

- [The Rust Book, 6.1: The `Option` Enum](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html#the-option-enum-and-its-advantages-over-null-values)
- [The Rust Book, 19.3: Match guards](https://doc.rust-lang.org/book/ch19-03-pattern-syntax.html#extra-conditionals-with-match-guards)
- [std docs: `Option`](https://doc.rust-lang.org/std/option/enum.Option.html)
- [docs.rs/csv](https://docs.rs/csv) and the [csv tutorial](https://docs.rs/csv/latest/csv/tutorial/index.html)
- [serde.rs: Using derive](https://serde.rs/derive.html)
- [How tests work](../day-01/README.md#how-tests-work), a refresher from Day 1
