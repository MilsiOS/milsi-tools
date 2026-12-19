# Basic Input

This page shows the simple ways to ask for text.

## Ask for text

```rust
let city = input("Your city: ");
```

You get the answer without the newline at the end.

## Ask for raw text

Sometimes you want the answer exactly as typed, including spaces and the newline.

```rust
let raw = input_raw("Type anything: ");
```

## Read a line without a question

```rust
let line = input_line();
```

## Summary

- `input` — ask and get clean text.
- `input_raw` — ask and get exactly what was typed.
- `input_line` — read a line with no question.
