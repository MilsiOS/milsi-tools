# Generic Parsing

This page shows how to read any type you want from text.

## Read once

```rust
let value = input_parse::<i32>("Enter a number: ");
```

The type inside `<...>` tells the library what to read. You can use `i32`, `u64`, `usize`, `f64`, and more.

## Read until valid

```rust
let value = input_parse_loop::<i32>("Enter a number: ", "Please enter a whole number.");
```

If the answer is wrong, the program prints your message and asks again.

## Summary

- `input_parse::<T>` — read any type once.
- `input_parse_loop::<T>` — read any type until valid.
