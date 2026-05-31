fn matchexp(){
    let age=35;
    match age{
        35 => {
            println!("Good you are still young");

        }
        _ => {
            println!("You are older then 35");

        }
    }
}

fn main(){
matchexp();
}