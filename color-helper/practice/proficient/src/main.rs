use color_helper::{paint_style, Color, Style};

fn progress(done: usize, total: usize) -> String {
    let percent = if total == 0 { 0 } else { done * 100 / total };
    let color = if percent < 50 { Color::Red } else if percent < 100 { Color::Yellow } else { Color::Green };
    color_helper::paint(&format!("[{}%]", percent), color)
}

fn main() {
    for step in 0..=10 {
        println!("{} {}", progress(step, 10), paint_style("working", Style::Italic));
    }
}
