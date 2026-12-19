/// Print formatted text and add a newline unless the output ends in a space or `\n`.
///
/// A trailing ASCII space keeps the line open and flushes standard output so
/// a prompt is visible immediately. Explicit line endings are preserved.
/// The last character of the formatted output determines the behavior.
///
/// Import this macro explicitly to distinguish it from [`std::print!`].
/// The standard [`println!`] macro remains available.
///
/// ```
/// use input_helper::print;
///
/// print!("Hello, world!");
/// print!("Hello, ");
/// print!("world!\n");
/// print!("Score: {}", 42);
/// println!("Done");
/// ```
///
/// # Panics
///
/// Panics if writing to standard output fails.
#[macro_export]
macro_rules! print {
    () => {
        ::std::println!()
    };
    ($($arg:tt)+) => {{
        let text = ::std::format!($($arg)+);
        if text.ends_with(' ') {
            ::std::print!("{}", text);
            let _ = ::std::io::Write::flush(&mut ::std::io::stdout());
        } else if text.ends_with('\n') {
            ::std::print!("{}", text);
        } else {
            ::std::println!("{}", text);
        }
    }};
}
