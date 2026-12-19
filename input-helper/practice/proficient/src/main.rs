use input_helper::{input, input_int, input_required};

fn ask_score(label: &str) -> Option<i64> {
    input_int(&format!("{} score: ", label))
}

fn main() {
    let student = input_required("Student: ");
    let scores: Vec<i64> = ["math", "rust", "english"]
        .iter()
        .filter_map(|s| ask_score(s))
        .collect();
    let avg = if scores.is_empty() {
        0.0
    } else {
        scores.iter().sum::<i64>() as f64 / scores.len() as f64
    };
    println!("{} average: {:.2}", student, avg);
    let _ = input("Press Enter...");
}
