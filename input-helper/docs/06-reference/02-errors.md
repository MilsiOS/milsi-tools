# Error Messages

Here is what the built-in error messages mean.

## "Error: enter a whole number."

The answer was not a whole number like `3`, `-5`, or `100`. The program will ask again.

## "Error: enter a number."

The answer was not a number like `3.14` or `-0.5`. The program will ask again.

## "Error: enter a number from 1 to N."

The answer was not a number between 1 and the size of the list. The program will ask again.

## "Error: enter yes or no."

The answer was not one of the accepted yes or no answers. The program will ask again.

## "Error: field cannot be empty."

The field is required, and the person pressed Enter without typing anything. The program will ask again.

## "Error: password cannot be empty."

The password field is required, and the person typed nothing. The program will ask again.

## Custom messages

With `input_parse_loop`, you choose the message yourself:

```rust
let value = input_parse_loop::<i32>("Enter a number: ", "That is not a number.");
```
