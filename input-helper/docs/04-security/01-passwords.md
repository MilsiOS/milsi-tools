# Passwords

This page shows how to ask for a password.

## Ask for a password

```rust
let secret = input_password("Password: ");
```

The password is not shown on screen.

## Required password

If the password must not be empty:

```rust
let secret = input_password_required("Password: ");
```

## Summary

- `input_password` — hidden password input.
- `input_password_required` — hidden password that cannot be empty.
