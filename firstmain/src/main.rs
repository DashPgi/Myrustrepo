fn main(){
    let mut x : String = String::from("hello");
    let y =  &x;

    let y = &mut x;
    
    *y = String::from("test");

    println!("{y}");
    println!("{x}");
}