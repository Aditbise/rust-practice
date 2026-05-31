//funtctions in rust 
fn sing(){
    println!("la la la la la")
}
//function calls in rust
fn add(x:i32 ,y:i32)->i32{
    x+y;
}
//function last value is automaically its return value that mostly dont require a semi colon
fn square(x:i32)->i32{
    x*x
}
fn main(){
let sq:i32=square(2);
println!("{sq}");
}