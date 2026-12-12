fn main(){
    let x : String = String::from("test"); // first owner
    println!("{}",x);

    let x = second(x); // second owner
    println!("{}",x); // third owner
}
fn second(mut x : String) -> String{
    x.push_str("world");

    println!("{}",x);
    x // return to main() or third owner
}