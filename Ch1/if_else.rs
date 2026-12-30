use std::io::stdin;

// ! IF else
fn main1() {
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

// ! If else problem
fn main2(){
    println!("Enter Your age: ");

    let mut text = String::new();
    stdin().read_line(&mut text).expect("Could not read");

    let age: i32 = text.trim().parse().expect("Not a Number");

    if age > 100 {
        println!("Enter valid age");
    } else if age > 80 {
        println!("You are senior citizen");
    }
    else if age > 60 {
        println!("You are old");
    }
    else if age > 40 {
        println!("You are elder");
    }
    else if age > 18 {
        println!("You are Adult");
    }
    else if age > 1{
        println!("You are kid");
    }
    else {
        println!("Enter valid age <");
    }
}

fn main(){
    main2();
}