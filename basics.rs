fn main(){
    //variable declaration
    let first_word="Hello";

    //Constant declaration
    const PI:f32=3.14159;
    
    // 'mut' means mutable value , that can be changed or modified or updated later on
    let mut second_word="World";
    
    //eprint! is used to print in the stderr stream
    //print! is used to print in the stdout stream
    println!("{},{}!",first_word,second_word);
    eprintln!("{} , {}",first_word,second_word);
    
    //if a value is 0 or 1 it is automatically taken as boolean type
    let mut flag:bool=false; 
    let mut flag=false; // if the value of a boolean variable is true of false it wil automatically be taken as boolean type
    let mut flag=0; 
    
    // we can define a value by this method too
    let mut name:char='R';
    
    //we can use tuple and array like this respectively 
    let tuple=(5,'as',"Hello",true,1.5); // use () for tuple
    let array=[1,2,3,4,5]; // use [] for array
    
    // we can also define a value like this,if type is not defined then by default it is i32
    let val:i32=-10; // 'i' in i32 means they are integer means signed value
    let val:u32=20; // 'u' in u32 means they are unsigned integer means unsigned value
    
    let val:i64=-10000000; // 'i' in i64 means they are integer means signed value of 64-bit
    let val:u64=20000000; // 'u' in u64 means they are unsigned integer means unsigned value of 64-bit
    
    //floating point numbers are always signed value ,if type is not defined then by default it is f64
    let val:f32=5.75; // 'f' in f32 means they are foating point number of 32-bit ,we use 'f32' for better graphic rendering 
    let val:f64=10.002; // 'f' in f64 means they are foating point number of 64-bit ,we use 'f64' for better precision
    
    //character is the coolst one so far in this file for me
    let character:char='A';//if any value is defined within '' it is automatically inferred as a character type
    let character:char='😎';//character type represents single unicode character can also store emojies
    let character:char='क';//character type represents single unicode character can also store characters from other languages
    
    //touple can also be initialized like this ,tuple onways contain the values same number as mentioned in their type signature
    let tuple:(i32,char,bool)=(10,'R',true); // here we have defined the types of each value in the tuple
    // This is invalid because the value has < 3 elements
    // let tuple_with_3_ints: (i32, i32, i32) = (1, 2);
    // This is invalid too because the value has > 3 elements
    // let tuple_with_3_ints: (i32, i32, i32) = (1, 2, 3, 4);
    
    //to get a value from tuple we can do this
    let value=tuple.0; // this will get the first value from the tuple which returns 10
    //destructing of tuple is done by this method
    let matrix=('a',5);
    let (column,row)=matrix;
    
    //array is defined like this syntax:- let name: [data type;number of values]=[1st value,2nd value,3rd value,so on...]
    let checks: [bool;3] = [true,false,true];//means that arrayt contains 3 boolean values by default 
    //to get a value from array we can do this
    let value=checks[1];//this will returnthe 2nd value in array
    //destructing in array work like this
    let check: [i32;3] = [2,3,5];
    let [a1,a2,a3]=check;
    
    //use of if statements
    let temperature=8;
    if temperature <=10{
        println!("The weather is cold");
    }
    else if temperature>10 && temperature<=20
    {
        println!("Its worm");
    }
    else {
        println!("Its hot");
    }
    //you can also store the value in the result using if expression
    let weather = if temperature <=10{
        "cold"
    }
    else if temperature>10 && temperature<=20
    {
        "worm"
    }
    else {
        "hot"
    }
    println!("The weather is {}",weather);
    //rust requires all branches of an if expression to return the same type. 
    //let flag = false;
    // This would error!
    // let six = if flag { 6 } else { "six" };
    
    //there a 3 types of loop in rust loop,while,for
    //'loop' create infinite loop until 'break' is used
    let mut attempt=0;
    loop{
        println!("Connecting..");
        attempt =attempt+3;
        if attempt>=10 {
            println!("Failed after 10 attempts");
            break;
        }
    }
    
    //'while' loop
    let mut battery=100;
    while battery>0{
        println!("Battery: {}",battery);
        battery=battery-1;
    }
    
    //'for' loop 
    // 1..4 is the range this loop iterates over 1,2,3 
    for number in 1..4{
        println!("Count:{}",number);
    }
    //1..=4 is the range this loops over 1,2,3,4
    for number in 1..=4{
        println!("Count:{}",number);
    }
}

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
let sq:i32=square(2);
println!("{sq}");

