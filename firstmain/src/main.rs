struct square {
    width : i32 ,
}

impl square {
    fn new(width : i32) -> i32{
        square{
            width,
        };
        width
    }
}
fn main(){
    let moraba = square::new(20);
    let area = moraba*moraba;
    println!("area : {area}");
}