// ! INPUT

use std::io::stdin;

fn main3(){
    use std::io::stdin; //std::io contain input/output ans stdin used to avoid ::


    let mut name = String::new();

    //@ .read_line(...)   This waits for you to type something and press Enter

    //@ expect if fails this massege

    stdin().read_line(&mut name).expect("Could not read"); 
    println!("Hello, {}", name.trim());

}


// ! INPUT AS NUMBERS
fn main4(){

    println!("Enter your age: ");

    let mut text = String::new();
    stdin().read_line(&mut text).expect("Could not read");

    let age: i32 = text.trim().parse().expect("Not a number");
    // @ i32 means int
    //@ .trim()	removes spaces and Enter from both ends
    //@ .parse()	tries to turn the text into a number	success or error
    
    println!("Next year you will be {}", age + 1);
}

fn main(){
    main4();
}