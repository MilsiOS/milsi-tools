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