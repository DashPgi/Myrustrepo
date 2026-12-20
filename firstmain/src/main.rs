fn main(){
    let x : i32 = 5;

    match x {
        1 => println!("Monday"),
        2 => println!("Tuesday"),
        3 => println!("Wednesday"),
        4 => println!("Thursday"),
        5 => println!("Friday"),
        6 => println!("Saturday"),
        7 => println!("Sonday"),
        _ => println!("Invalid Day number"),
    }
}