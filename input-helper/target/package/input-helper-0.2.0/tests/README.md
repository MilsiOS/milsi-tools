# Tests

This folder contains small checks that make sure input-helper works correctly.

## How to run

Open a terminal in the input-helper folder and run:

```
cargo test
```

## What is checked

- Yes/no answers are understood in different forms.
- Single characters are read correctly.
- Numbers of different types are read correctly.
- Invalid text does not crash the program.

## Why tests matter

Tests help catch mistakes early. If you change the library later, run the tests again to make sure nothing broke.