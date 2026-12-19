# Function List

Here is every function in input-helper at a glance.

## Output

Use `use input_helper::print;` to select the crate's macro explicitly.
`print!("Hello")` adds a newline. A trailing space keeps the line open,
and `print!("Hello\n")` writes exactly one newline. These rules also apply
to formatted output such as `print!("Score: {}", 42)`.

## Basic input

- `input(prompt)` — ask for text, get clean text.
- `input_raw(prompt)` — ask for text, get exactly what was typed.
- `input_line()` — read a line with no question.
- `input_opt(prompt)` — read safely, returns `Some` or `None`.
- `input_line_opt()` — read a line with no question, returns `None` at end of input.

## Types

- `input_int(prompt)` — whole number once.
- `input_f64(prompt)` — decimal number once.
- `input_i32(prompt)` — small signed number once.
- `input_u32(prompt)` — small unsigned number once.
- `input_u64(prompt)` — big unsigned number once.
- `input_usize(prompt)` — index number once.
- `input_parse::<T>(prompt)` — any type once.
- `input_bool(prompt)` — yes or no once.
- `input_char(prompt)` — single character once.

## Loops

- `input_int_loop(prompt)` — whole number until valid.
- `input_f64_loop(prompt)` — decimal number until valid.
- `input_parse_loop::<T>(prompt, err)` — any type until valid.
- `input_int_in_range(prompt, min, max)` — whole number inside a range.

## Required fields

- `input_required(prompt)` — text that cannot be empty.

## Choices

- `input_yes_no(prompt)` — safe yes or no question.
- `input_choice(prompt, options)` — pick an item and get its position.
- `input_choice_value(prompt, options)` — pick an item and get the item itself.

## Passwords

- `input_password(prompt)` — hidden password input.
- `input_password_required(prompt)` — hidden password that cannot be empty.
- `input_password_confirm(prompt)` — hidden password typed twice, checks they match.

All loop helpers stop at end of input and return a safe default instead of
waiting forever. See `docs/06-reference/02-errors.md`.
