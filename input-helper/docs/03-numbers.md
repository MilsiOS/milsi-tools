# Numbers

This page shows how to ask for numbers.

## Whole numbers

```rust
let age = input_int("Your age: ");
```

You get `Some(number)` if the answer was a whole number, or `None` if it was not.

## Decimal numbers

```rust
let height = input_f64("Your height in meters: ");
```

## Asking until the answer is right

If you want to keep asking until the person types a valid number, use the loop versions.

```rust
let age = input_int_loop("Your age: ");
let height = input_f64_loop("Your height: ");
```

The program will politely ask again if the answer is wrong.

## Other number types

You can ask for other kinds of numbers too.

```rust
let small = input_i32("Small number: ");
let positive = input_u32("Positive number: ");
let big = input_u64("Big number: ");
let index = input_usize("Index: ");
```

## Any type you want

If you need another type, use the generic version.

```rust
let value = input_parse::<i32>("Enter a number: ");
let value = input_parse_loop::<i32>("Enter a number: ", "Please enter a whole number.");
```

## Summary

- `input_int` and `input_f64` — ask once.
- `input_int_loop` and `input_f64_loop` — ask until valid.
- `input_i32`, `input_u32`, `input_u64`, `input_usize` — specific number types.
- `input_parse` — any type that can be read from text.