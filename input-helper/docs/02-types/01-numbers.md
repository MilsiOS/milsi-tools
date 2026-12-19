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

## Summary

- `input_int` — whole number once.
- `input_f64` — decimal number once.
- `input_int_loop` — whole number until valid.
- `input_f64_loop` — decimal number until valid.
