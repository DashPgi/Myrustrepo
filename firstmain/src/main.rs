fn main(){
    let mut x : String = String::from("hello");
    let y =  &x;

    println!("{:p}",&x);
    println!("{:p}", y);
    let y = &mut x;
    
    *y = String::from("test");

    println!("{y}");
    println!("{x}");
    println!("{:p}",&x);
    println!("{:p}", y);
}