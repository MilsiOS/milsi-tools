# Required Fields and Passwords

This page shows how to make a field required and how to ask for a password.

## Required text

If a field must not be empty, use this:

```rust
let name = input_required("Your name: ");
```

The program keeps asking until the person types something.

## Passwords

To ask for a password without showing it on screen:

```rust
let secret = input_password("Password: ");
```

If the password must not be empty:

```rust
let secret = input_password_required("Password: ");
```

## Summary

- `input_required` — text that cannot be empty.
- `input_password` — hidden password input.
- `input_password_required` — hidden password that cannot be empty.