# Pick from a List

This page shows how to let a person pick an item from a list.

## Pick and get the position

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

- `input_choice` — pick an item and get its position.
- `input_choice_value` — pick an item and get the item itself.
