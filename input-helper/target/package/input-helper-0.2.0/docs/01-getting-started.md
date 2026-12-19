# Getting Started

Welcome to input-helper! This little library makes talking to a person through the console easy and safe.

## What it does

When a program asks a question, it needs to read the answer. Doing that by hand every time is boring and easy to get wrong. input-helper gives you one simple call for each kind of question.

## First example

Add the library to your project, then write:

```rust
use input_helper::*;

fn main() {
    let name = input("Your name: ");
    println!("Hello, {}!", name);
}
```

Run it, type your name, and the program will greet you.

## Why it is nice

- One line asks a question and gives you the answer.
- Extra spaces at the end are removed for you.
- If something goes wrong, the program does not crash.

## Next steps

Read `02-basic-input.md` to see all the ways to ask for text.