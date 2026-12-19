use input_helper::*;

fn main() {
    let small = input_parse_loop::<i32>("Enter i32: ", "Error: need i32");
    let unsigned = input_parse_loop::<u64>("Enter u64: ", "Error: need u64");
    let idx = input_parse_loop::<usize>("Enter usize: ", "Error: need usize");
    println!("{} {} {}", small, unsigned, idx);
}
