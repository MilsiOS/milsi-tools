use input_helper::*;

fn main() {
    let pass = input_password_required("Password: ");
    println!("Password length: {}", pass.len());
}
