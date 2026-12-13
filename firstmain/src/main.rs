fn main(){
    let x = 12;
    let y = &x;
    println!("{}",x);
    println!("{}",y);

    println!("Address of y: {:p}", y);
    println!("Address of x (reference): {:p}", &x);
}