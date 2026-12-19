# Yes or No

This page shows how to ask a yes or no question.

## Ask yes or no

```rust
let again = input_yes_no("Try again? (yes/no): ");
```

## What answers are accepted

Yes: `y`, `yes`, `1`, `true`.

No: `n`, `no`, `0`, `false`.

If the answer is something else, the program asks again.

## Summary

- `input_yes_no` — safe yes or no question.
- Accepts common answers in any case.
