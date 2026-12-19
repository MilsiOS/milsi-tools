# Safe Reading

This page shows how to read input safely when it may end.

## What is EOF

EOF means "end of input". It happens when the user presses Ctrl+D on Linux or Ctrl+Z on Windows, or when input comes from a file that has ended.

## Safe reading

Use `input_opt` to get an answer or `None` if input ended.

```rust
match input_opt("Type something: ") {
    Some(text) => println!("You typed: {}", text),
    None => println!("Input closed."),
}
```

## Why it matters

Without this, a program that expects input can crash when input ends. `input_opt` lets the program stop gently instead.

## Summary

- `input_opt` — returns `Some(text)` or `None`.
- The program does not crash when input ends.
