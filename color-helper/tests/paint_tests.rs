use color_helper::*;

#[test]
fn paint_wraps_with_codes() {
    let s = paint("hi", Color::Red);
    assert_eq!(s, "\x1b[31mhi\x1b[0m");
}

#[test]
fn bg_paint_works() {
    let s = paint_bg("hi", Color::Blue);
    assert_eq!(s, "\x1b[44mhi\x1b[0m");
}

#[test]
fn rgb_paint_works() {
    let s = paint("hi", Color::Rgb(1, 2, 3));
    assert_eq!(s, "\x1b[38;2;1;2;3mhi\x1b[0m");
}

#[test]
fn style_paint_works() {
    let s = bold("hi");
    assert_eq!(s, "\x1b[1mhi\x1b[0m");
}

#[test]
fn full_paint_works() {
    let s = paint_full("hi", Color::Green, Style::Bold);
    assert_eq!(s, "\x1b[1;32mhi\x1b[0m");
}

#[test]
fn rgb_helpers_work() {
    assert_eq!(paint_rgb("hi", 1, 2, 3), "\x1b[38;2;1;2;3mhi\x1b[0m");
    assert_eq!(paint_bg_rgb("hi", 1, 2, 3), "\x1b[48;2;1;2;3mhi\x1b[0m");
    assert_eq!(Color::from_rgb(1, 2, 3), Color::Rgb(1, 2, 3));
}

#[test]
fn multiple_styles_work() {
    let s = paint_styles("hi", &[Style::Bold, Style::Underline]);
    assert_eq!(s, "\x1b[1;4mhi\x1b[0m");
    assert_eq!(paint_styles("hi", &[]), "hi");
}

#[test]
fn extra_style_helpers_work() {
    assert_eq!(blink("hi"), "\x1b[5mhi\x1b[0m");
    assert_eq!(reverse("hi"), "\x1b[7mhi\x1b[0m");
    assert_eq!(hidden("hi"), "\x1b[8mhi\x1b[0m");
}

#[test]
fn strip_ansi_removes_codes_but_keeps_text() {
    let colored = format!("{} and {}", paint("red", Color::Red), bold("bold"));
    assert_eq!(strip_ansi(&colored), "red and bold");
    assert_eq!(strip_ansi("plain"), "plain");
}
