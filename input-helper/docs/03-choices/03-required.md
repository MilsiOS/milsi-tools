# Required Fields

This page shows how to make a field required.

## Required text

If a field must not be empty, use this:

```rust
let name = input_required("Your name: ");
```

The program keeps asking until the person types something.

## Why use it

Some fields are important and should not be left empty. This function keeps asking until the person types real text.

## Summary

- `input_required` — text that cannot be empty.
