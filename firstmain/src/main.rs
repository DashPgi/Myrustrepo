fn main(){
    let mut x : i32 = 18;
    let mut y : i32 = 23;

    println!("x : {x} and y : {y}");
    let temp = x; 
    x = y;
    y = temp;

    println!("x : {x} and y : {y}");
}
