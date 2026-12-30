use std::io;

fn main() {
    let mut number = String::new();
    let mut stop = String::new();

    println!("Enter your number and get the multiplication table\n");
    io::stdin()
        .read_line(&mut number)
        .expect("Unable to read line");

    println!(
        "Enter where you want the multiplication table to stop!! Press enter to ignore, 12 is Select by default"
    );
    io::stdin()
        .read_line(&mut stop)
        .expect("Unable to read limit)");

    let stop: u32 = stop.trim().parse().expect("Enter a valid limit");
    let number: u32 = number.trim().parse().expect("Enter a valid number");

    let limit: u32 = 13;
    let mut hold = 1;
    loop {
        println!("{} * {} = {}", number, hold, hold * number);
        hold += 1;
        if hold == stop + 1 {
            break;
        }
    }
}
