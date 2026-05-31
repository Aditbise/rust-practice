
fn main(){
    //integers type initialization
    let int1:i32=10;
    let int2:u32=12;
    let int3:i64=34;
    let int4:u64=45;
    let int4:usize=52;
    let int4:isize=53; // and it can go on using BigInt library but these are the default ones currently mostly used

    //float type initialization
    let flo1:f32=10.223;
    let flo2:f64=10.223;
    
    //Boolean type initialization
    let bool1:bool=true

    //Boolean type initialization
    let char1:char='A'
    let char2:char='😎'
    
    //String type initialization
    let string1:String=String::new();
    let string2:String=String::from("hello");
    let s3="world".to_string();

    //Array 
    let array1:[i32,3]=[1,2,3];
    let array2=[0;5] // [0,0,0,0,0]

    //Vector 
    let vec1:Vector<i32>=Vec::new();
    let vec2=vec![1,2,3];

    //Tuple
    let t:(i32,String,char,f32)=(1,"hhello",'A',2.323);
    //to check more about tuple check basics.rs file

    //Option
    let option1:Option<i32>=Some(10); // Some(*any value*) can also be used as many times with different option 
    let option2:Option<i32>=None; // None can also be used as many times with different option 

    //Structure
    struct structureperson{
        age:i32;
        name:String;
    }
    let p=structureperson{
        age:20;
        name:String::from("Me");
    }

    //Enum
    enum enumdirection{
        up,
        down,
        right,
        left
    }
    let d=enumdirection::up;

    //Constant
    const PI:f32=3.14159;

    let x:i32=Default::default(); //0
    let b:bool=Default::default();     // false
    let s:String=Default::default();   // ""
    let v:Vec<i32>=Default::default(); // []


}