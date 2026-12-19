use color_helper::{Color, PaintExt, paint};

fn main() -> Result<(), String> {
    let brand = Color::from_hex("#6a5acd")?;
    println!("{}", paint("SlateBlue", brand));
    println!("{}", "white text".color("#ffffff")?);
    println!("{}", "red background".bg_color("ff0000")?);
    println!("{}", "short hex".color("#0f0")?);

    match Color::from_hex("#xyz") {
        Ok(_) => println!("unexpected success"),
        Err(error) => println!("Invalid color: {}", error),
    }
    Ok(())
}
