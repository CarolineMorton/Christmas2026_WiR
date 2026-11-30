# Day 4: The Great Sort

_Topic: `Vec` and iterators_

## The story so far

_Previously: the Workshop is rebuilding its cocoa-soaked delivery system in Rust. Every child has a gift, and Pip has learned how to load presents onto a sleigh without losing anything along the way._

The presents were wrapped and piled by the door. Clementine, the reindeer, looked at the pile, then at their harness, then back at the pile.

"100 kilos," they said. "Not one gram more. My back isn't what it was."

Bramble, the elder elf, had already started loading. "First come, first served," they said, picking up the present at the front of the queue. "That's how we've always done it."

Pip watched the sleigh fill up with socks, books and teddies. When Bramble reached for the next present, a giant teddy, Clementine shook their head. There were ninety nine kilos on already and only one kilo of space left. There were socks further back that would have fitted, but they weren't next in the queue.

"What if," said Pip, "we put the heavy things on first? Then the little things can go in the gaps."

Bramble frowned, but Juniper smiled.

"Try it," said Juniper, "but you'll need to sort the whole pile first."

## Today you'll learn

- How to get at a struct inside a struct, and why you'd write a method instead
- How to use a `Vec` properly: making one, adding to it, and reading from it
- What `&[Present]` means, and why it's like `&str`
- How to write a **closure**: a small function without a name
- How to use **iterators**, and find the methods you need in the docs
- How to sort a `Vec` with `sort_by_key`

## The pipeline

```text
letter ──Day 1──▶ name and town ──Day 2──▶ Child + Gift ──Day 3──▶ present ──Day 4──▶ sorted, heaviest first ──▶ loaded sleigh
                                                                                                         └──▶ left for the next trip
```

Every gift now has a weight, and every sleigh has a `max_kg`, the most its reindeer can pull. The presents piled up by the door are in `pile()` in `src/lib.rs`: 45 of them, weighing 113 kg in all, and Clementine can only pull 100. Today you'll load the sleigh as well as you can, and set aside whatever doesn't fit.

## A struct inside a struct

On Day 2, a gift was just its kind: a teddy, socks or a book. Now `Gift` is a struct of its own, with a `kind` and a `weight_kg`, because not every book weighs the same. A paperback is 1 kg, and an atlas is 4.

```rust
pub struct Gift {
    pub kind: GiftKind,
    pub weight_kg: u32,
}
```

A `Present` holds a `Child` and a `Gift`, so to get at the weight, you go through one field and then another, with a dot each time:

```rust
let atlas = Present::new(ada, Gift::new(GiftKind::Book, 4));

atlas.gift.weight_kg   // 4
atlas.gift.kind        // GiftKind::Book
atlas.child.name       // "Ada"
```

### Why write a method?

That works, but then every piece of code that weighs a present has to know the weight is kept inside the gift. If that ever changes (say the wrapping paper starts to count too), you'd have to find every `present.gift.weight_kg` and change it. It also means you could make the fields private later, and nothing else would need to change.

So the first function to write today is `Present::weight`. Everything else should use it, rather than reaching into the gift. Then the rest of your code only needs to know that a present has a weight, not where the weight comes from.

## `Vec`, properly

On Day 3 you met `Vec` briefly. A `Vec<T>` is a list of values of type `T` that can grow and shrink, and all the values have to be the same type. Here, `T` is `Present`.

```rust
let mut presents: Vec<Present> = Vec::new();   // an empty list
presents.push(teddy);                           // add to the end (needs `mut`)
presents.len()                                  // how many are in it
presents[0]                                     // the first one (counting starts at 0)
presents.is_empty()                             // true if there's nothing in it

let kinds = vec![GiftKind::Teddy, GiftKind::Book];   // the `vec!` macro makes one with values already in it
```

### `&[Present]`: a borrowed view of a `Vec`

Some of today's functions take `presents: &[Present]`, not `&Vec<Present>`. This is a **slice**: a borrowed view of a list of presents, without caring where the list is kept.

It's the same idea as Day 1: a `String` owns its text and `&str` borrows a view of it. A `Vec<Present>` owns its presents and `&[Present]` borrows a view of them. And just as you can pass a `&String` where a `&str` is wanted, you can pass a `&Vec<Present>` where a `&[Present]` is wanted:

```rust
let presents = vec![teddy, book];
count_books(&presents);   // &Vec<Present> turns into &[Present] for you
```

## Closures

A **closure** is a small function without a name, written in place, with its inputs between two `|` bars:

```rust
|present| present.weight()
```

That's a function that takes a `present` and gives back its weight. It's the same as writing:

```rust
fn weigh(present: &Present) -> u32 {
    present.weight()
}
```

but short enough to pass straight into another function. Rust works out the types for you.

## Iterators

On Day 3 you went through a list with a `for` loop. An **iterator** is another way: you describe each step, one after another, and Rust runs them all for you.

```rust
let book_weights: Vec<u32> = presents
    .iter()                                                  // go through the presents, borrowing each one
    .filter(|present| present.gift.kind == GiftKind::Book)   // keep only the books
    .map(|present| present.weight())                         // turn each one into its weight
    .collect();                                              // gather them into a Vec
```

Read it from top to bottom: _take the presents, look at each one, keep the books, turn each into a weight, gather them up._

The [`Iterator` docs](https://doc.rust-lang.org/std/iter/trait.Iterator.html) list dozens of methods like these. Have a browse before you start: a few of them will save you a lot of work today.

`iter()` _borrows_ each item, just like `for present in &presents` on Day 3, so the original list is still there afterwards.

### Sorting

[`sort_by_key`](https://doc.rust-lang.org/std/primitive.slice.html#method.sort_by_key) sorts a `Vec` in place, using a closure to say what to sort by. It sorts smallest first, so to sort biggest first, have a look at [`std::cmp::Reverse`](https://doc.rust-lang.org/std/cmp/struct.Reverse.html).

`sort_by_key` is **stable**: if two presents weigh the same, they stay in the order they were in, and the tests rely on this.

## Tasks

Make the tests in `tests/day_04.rs` pass. Each function in `src/lib.rs` has a `todo!()` and a doc comment saying what it's for.

When you're done, look at the test called `test_loads_the_pile`. If Bramble had loaded the pile in the order it arrived, Clementine would have stopped at 99 kg, with Freya's 5 kg giant teddy next in the queue, but heaviest first, they carry the full 100 kg.

## Resources

- [The Rust Book, 8.1: Storing Lists of Values with Vectors](https://doc.rust-lang.org/book/ch08-01-vectors.html)
- [The Rust Book, 13: Closures and Iterators](https://doc.rust-lang.org/book/ch13-00-functional-features.html)
- [std docs: `Vec`](https://doc.rust-lang.org/std/vec/struct.Vec.html)
- [std docs: `Iterator`](https://doc.rust-lang.org/std/iter/trait.Iterator.html)
- [Rust by Example: Closures](https://doc.rust-lang.org/rust-by-example/fn/closures.html)
- [How tests work](../day-01/README.md#how-tests-work), a refresher from Day 1
