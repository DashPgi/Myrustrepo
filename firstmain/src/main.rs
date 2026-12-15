fn main(){
    let mut x : i32 = 18;
    let mut y : i32 = 23;
    println!("x : {x}");
    let temp = x;
    println!("x : {x}");

    println!("x : {x} and y : {y}");


    println!("x : {x} and y : {y}");
}
fn swap(mut x:i32,y:i32){
    let mut temp : i32 ;
    temp = x;
    x = y;
    y = temp;
}