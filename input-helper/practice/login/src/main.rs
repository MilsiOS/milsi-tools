use input_helper::*;

fn main() {
    let user = input_required("Username: ");
    let pass = input_password_required("Password: ");
    if user == "admin" && pass == "secret" {
        println!("Welcome, {}!", user);
    } else {
        println!("Wrong username or password.");
    }
}