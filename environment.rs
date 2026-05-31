use std::env //to uuse environment variable
fn main(){
    let key ="abc";
    std::env::set_var(key,"123"); //set value for the key
    match env::var(key){
        Ok(val) => println!("{}: {:?}",key,val),
        Err(e) => println!("Error {}: {}",key,e),

    }
}