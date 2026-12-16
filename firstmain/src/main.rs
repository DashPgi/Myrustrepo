fn main(){
    let mut a = String::new();
    let mut b = String::new();
    std::io::stdin().read_line(&mut a);
    std::io::stdin().read_line(&mut b);


    let x = a.trim().parse();
    let y = b.trim().parse();
    let message : String = String::from("hello World!");
    let sliceMessage  = &message[x..n];

    println!("message : {message} and sliceMessage : {sliceMessage}");
}
