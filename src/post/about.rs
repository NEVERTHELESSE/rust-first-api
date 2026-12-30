use std::io;

fn main() {
    let mut name = String::new();
    let mut number = String::new();

    println!("Enter your name:");
    io::stdin()
        .read_line(&mut name)
        .expect("Failed to read input");

    println!("Hello, {}", name.trim());

    println!("Please enter your number");
    io::stdin()
        .read_line(&mut number)
        .expect("Failed to read number");
    let number: u32 = number.trim().parse().expect("Enter a valid number");
    println!("your number is {}", number);
}
