# Choices and Yes/No

This page shows how to ask a person to pick from a list or answer yes or no.

## Yes or no

```rust
let again = input_yes_no("Try again? (yes/no): ");
```

The program understands `y`, `yes`, `1`, `true` as yes, and `n`, `no`, `0`, `false` as no. If the answer is something else, it asks again.

## Pick from a list

```rust
let drinks = ["Coffee", "Tea", "Juice"];
let index = input_choice("Pick a drink (1-3): ", &drinks);
println!("You picked: {}", drinks[index]);
```

The person types a number from 1 to the size of the list.

## Pick and get the value directly

```rust
let drinks = ["Coffee", "Tea", "Juice"];
let drink = input_choice_value("Pick a drink (1-3): ", &drinks);
println!("You picked: {}", drink);
```

## Summary

- `input_yes_no` — safe yes/no question.
- `input_choice` — pick an item and get its position.
- `input_choice_value` — pick an item and get the item itself.