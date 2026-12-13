fn main(){
    // let x = 12;
    // let y = &x;
    // println!("{}",x);
    // println!("{}",y);

    // println!("Address of y: {:p}", y);
    // println!("Address of x (reference): {:p}", &x);


    let mut s = String::from("hello");
    println!("{s}");
    
    let r1 = &mut s;
    r1.push_str(" World");
    println!("{r1}");
    println!("{s}");
}