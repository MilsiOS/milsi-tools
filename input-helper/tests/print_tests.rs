use input_helper::print;
use std::process::Command;

#[test]
fn formatted_stdout() {
    // Run this test in a child so we can check the actual bytes sent to stdout.
    if std::env::var_os("INPUT_HELPER_PRINT_CHILD").is_some() {
        std::print!("<start>");
        print!("Hello, world!");
        print!("Hello, ");
        print!("world!\n");
        let name = "Ada";
        print!("{name}: ");
        print!("{:03}", 7);
        print!("{}", "one\n");
        print!("two\n\n");
        print!("windows\r\n");
        print!("{}", "\x1b[31mYour name: \x1b[0m");
        print!("");
        print!();
        println!("standard");
        std::print!("<end>");
        return;
    }

    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "formatted_stdout", "--nocapture"])
        .env("INPUT_HELPER_PRINT_CHILD", "1")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    let expected = concat!(
        "<start>Hello, world!\nHello, world!\n",
        "Ada: 007\none\ntwo\n\nwindows\r\n",
        "\x1b[31mYour name: \x1b[0m\n\n\nstandard\n<end>"
    );
    assert!(stdout.contains(expected), "unexpected stdout: {stdout:?}");
}
