# Day 3: Who Has the Sleigh Key?

_Topic: ownership and borrowing_

## The story so far

_Previously: the Workshop is rebuilding its cocoa-soaked delivery system in Rust. Pip has tidied the letters, and every child on the List now has a gift waiting for them._

You've been writing `&` since Day 1, in `&str` and `&self`. Today we are going to learn a bit more about what it really means.

"Where," asked Juniper, "is the sleigh key?"

The room went quiet. Clementine, the oldest of the sleigh reindeer, looked at the ceiling. Turnip, the youngest, who had only just arrived, looked behind them, in case it was there.

Bramble cleared their throat. "I lent it to someone. In 1987."

"Who?"

"I didn't write it down," said Bramble. "I _meant_ to."

Juniper sat Pip down with a mug of cocoa (well away from the Big Book). "This is the thing Rust is fussiest about," they said. "When you pass something to someone, Rust always knows whether you **gave** it to them or just **lent** it."

"What's the difference?"

"If you give it away, it's theirs. You can't use it any more. If you lend it, you get it back. And while it's lent out, Rust makes sure nobody scribbles on it unless you said they could."

Pip thought about the Big Book and the cocoa. "And the compiler checks all of that?"

"Every single time," said Juniper. "Before the code even runs. Nobody ever loses a sleigh key in Rust."

Bramble, from the corner, muttered something that sounded like _"well, that would have been useful."_

## Today you'll learn

- What **move**, **`&`** and **`&mut`** mean, well enough to explain them in your own words
- How to read a borrow-checker error and fix the code
- How to choose the right function signature: take ownership, borrow, or borrow mutably

## The pipeline

```text
letter  ──Day 1──▶  name and town  ──Day 2──▶  Child + Gift  ──Day 3──▶  present  ──▶  sleigh  ──▶  dispatched!
```

On Day 2, every child got a gift. Today each child and their gift are wrapped up together as a `Present`, loaded onto a sleigh, and sent on their way. The `Child`, `Gift`, `Present` and `Sleigh` types are already written for you in `src/lib.rs`.

Look at how a present is made:

```rust
let present = Present::new(zoe, Gift::Teddy);
```

`Present::new` takes `child: Child`, with no `&`. So Zoë is **given** to the present: she's inside it now, and `zoe` on its own can't be used any more. You'll see what happens if you try in Part B.

## Give or lend? The sleigh key, three ways

| You write             | It means                                          | With the sleigh key…                                                                                                  |
| --------------------- | ------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------- |
| `key: SleighKey`      | **Move.** Ownership is _given_ away.              | You hand the key over. It's theirs now. You can't use it again unless they give it back.                              |
| `key: &SleighKey`     | **Borrow.** You can read it, not change it.       | You let someone _look_ at the key. You get it back, unchanged. Lots of elves can look at the same time.               |
| `key: &mut SleighKey` | **Mutable borrow.** You can read _and_ change it. | You lend the key so someone can polish it. While they have it, nobody else can even look. You get it back afterwards. |

Three rules sit underneath all of this:

1. Every value has exactly **one owner**.
2. You can have **either** lots of `&` borrows **or** one `&mut` borrow, never both at once.
3. When the owner goes away (at the end of its `{ }` block), the value is cleaned up. No garbage collector needed.

That's what people mean when they say Rust is **memory safe**: you can't use something after it's gone, and two bits of code can't change the same thing at the same time by accident.

This is also why Day 1's functions took a `&str`: they only needed to _look_ at the letter, so they borrowed it.

## A list that can grow: `Vec`

A sleigh carries lots of presents, so `Sleigh` keeps them in a `Vec<Present>`: a list of presents that can grow. You'll meet `Vec` properly on Day 4. For today, you only need:

```rust
let mut presents = Vec::new();   // an empty list
presents.push(present);          // add one to the end (this changes the list, so it needs `mut`)
presents.len()                   // how many are in it
for present in &presents { }     // look at each one in turn
```

## Part A: choose the right borrow

In `src/lib.rs`, the signatures are written for you. Before you write each one, work out _why_ it borrows, mutably borrows, or takes ownership:

1. **`inspect_sleigh(&Sleigh)`**: describe the sleigh, for example `"Turnip is carrying 3 presents"`.
2. **`load_present(&mut Sleigh, Present)`**: put a present on the sleigh.
3. **`dispatch_sleigh(Sleigh)`**: send it off with `"{reindeer} has left with {n} presents"`.
4. **`hand_over_key(SleighKey, &str)`**: give the key to someone new and return it.

## Part B: fix Pip's code

Open `src/fixes.rs`. Pip has written three short functions that don't compile. Each one is wrapped in a `/* ... */` comment so the rest of the day still builds.

For each one:

1. Delete the `todo!()` line.
2. Delete the `/*` and `*/` around Pip's code.
3. Run `cargo test -p day-03` and **read the error**.
4. Fix it with the smallest change you can.

> **Heads up:** while a snippet is un-commented but not fixed, Day 3 won't compile at all, so _none_ of its tests will run. That's expected, it's the point of the exercise, and it doesn't affect any other day.

### How to read a Rust error

This is the error from Pip's first function:

```text
error[E0382]: borrow of moved value: `zoe`                          <- what went wrong
  --> day-03/src/fixes.rs:35:41                                     <- where: file, line, column
   |
29 |     let zoe = Child {
   |         --- move occurs because `zoe` has type `Child`, which does not implement the `Copy` trait
...
34 |     let present = Present::new(zoe, Gift::Teddy);
   |                                --- value moved here             <- the story of how it happened
35 |     let tag = format!("A teddy for {}", zoe.name);
   |                                         ^^^^^^^^ value borrowed here after move
   |
note: consider changing this parameter type in method `new` to borrow instead if owning the value isn't necessary
help: consider cloning the value if the performance cost is acceptable   <- a suggestion
   |
34 |     let present = Present::new(zoe.clone(), Gift::Teddy);
```

Read from the top down. The labelled lines tell you a little story: _this_ happened, then _that_. Every error code also has a longer explanation: try `rustc --explain E0382`.

The `note:` and `help:` lines are suggestions, and they aren't always the best fix. Don't follow the `note:` today: a struct that holds a borrow needs _lifetimes_, which we'll meet on Day 10.

## Explain it in your own words

When you open your pull request, add a few sentences to the description: **what's the difference between moving and borrowing?** There's no test for this one. Explaining it is the best way to check you've understood it, and reading other people's explanations in the Discussions thread is a great way to see it from a different angle.

### Hints and Tips

- Here you will see we have two files in `src/`. One is `lib.rs` and the other is `fixes.rs`. The `lib.rs` file contains the line `pub mod fixes;` which tells Rust to include the `fixes.rs` file as a module. In this case, we are using `lib.rs` as the main entry point for the crate - many projects use a `mod.rs` file instead.
- A `Vec` is a growable array type provided by the standard library. It stores elements contiguously in memory and allows you to add, remove, and access elements efficiently. If you have comes across vectors or arrays or lists in other languages, `Vec` is the Rust equivalent. It needs to have a specified element type, for example `Vec<i32>` for a vector of 32-bit integers. Unlike some other languages, you cannot mix and match element types within the same vector.

## Resources

- [The Rust Book, 4: Understanding Ownership](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html)
- [Rust by Example: Ownership and moves](https://doc.rust-lang.org/rust-by-example/scope/move.html)
- [Rust by Example: Borrowing](https://doc.rust-lang.org/rust-by-example/scope/borrow.html)
- [std docs: `Vec`](https://doc.rust-lang.org/std/vec/struct.Vec.html)
