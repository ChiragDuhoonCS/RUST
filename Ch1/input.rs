//! OUTPUT

#[allow(dead_code)] //@ rust give warning to hide it we used it
fn main1(){
    println!("Yo 
    im using output");
    println!("Here we use println!");
    println!("It can read
    white
    spaces")
}

// ! BASIC INPUT AND VARIABLES
fn main2(){
    //@ cant change varibale value after declared to make it changable use mut

    let name = "Chirag Duhoon";
    let mut age = 18; //@ can change value
    //@ rust will inform us about that
    age = 19;

    println!("My name is {name}");
    println!("My age is {age}");
}


fn main(){
    main2();
}