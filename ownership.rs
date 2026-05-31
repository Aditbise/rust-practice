fn main(){
    let s1=String::from("hello bois!!");
    let s2=s1;
    println!("{s2} ");

    let s3=s2.clone(); //this is used to make a copy of the string 
    // println!("{}", s1); 
    // This would error because s1 can no longer be used ,it only works for char or string type
    
    let i1=i32::from(34);
    let i2=i1;
    println!("{i2} {i1}"); //both integet is valid because ownership is not working for integer or other lenier type

    //types of borrow
    //1st immutable borrow
    let string1=String::from("yoyoyo cream!!");
    let string2=&string1;

    //2nd mutable borow
    let string3=&mut sting1;

    //for better understanding 
    // let mut string1 = String::from("hello");   
    // let string2 = &string1;        // points to same value but is immutable,Borrow(immutable)
    // let string3 = &mut string1;    // points to same value but is mutable,Borrow (mutable) - would error if string1 not mut in this case its not
    // let string4 = string1.clone(); // Copy 
    // let string5 = string1;         // Move - ownership moved to string5,string1 becomes invalid 

    //Slices let you reference collection parts, not the entire collection.
    //This way, you can work with collection segments without owning the whole thing.
    //This allows for flexible and safe data access.
    let string = String::from("Hello, World!");
    let hello = &string[0..5]; // hello_slice = "Hello"
    let world = &string[7..12]; // world_slice = "World"

}