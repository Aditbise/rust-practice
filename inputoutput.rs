use std::io //step 1 : declare the library

fn main(){
    let mut input=String::new(); //step 2: create a string variable
    
    //to take input of string
    io::stdin().read_line(&mut input).unwrap();
    input=input.trim().to_string();

}