use std::io::{self, Write};
use password_strength_checker::{check_strength, Strength};

fn main() {
    print!("Enter a password: ");
    io::stdout().flush().unwrap();

    let mut password = String::new();
    io::stdin().read_line(&mut password).unwrap();
    let password = password.trim();

    let (strength, _) = check_strength(password);

    println!("Password Strength: {:?}", strength);
}
