use input_helper::{input_parse_loop, input_password_required, input_required};

fn main() {
    let user = input_required("Username: ");
    let password = input_password_required("Password: ");
    let port: u16 = input_parse_loop("Port: ", "Enter a valid port");
    println!("user={} password_len={} port={}", user, password.len(), port);
}
