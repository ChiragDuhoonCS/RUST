use std::io::stdin;

fn main() {
    println!("Enter a number:");

    let mut text = String::new();
    stdin().read_line(&mut text).expect("Could not read");

    let number: i32 = text.trim().parse().expect("Not a number");

    if number > 0 {
        println!("Positive");
    } else if number < 0 {
        println!("Negative");
    } else {
        println!("Zero");
    }
}