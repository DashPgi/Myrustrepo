fn main(){
    let mut inputa : String = String::new();
    let mut inputb : String = String::new();

    std :: io :: stdin().read_line(&mut inputa);
    std :: io :: stdin().read_line(&mut inputb);

    let  mut a : i32 = inputa.trim().parse().expect("error");
    let  mut b : i32 = inputb.trim().parse().expect("error");

    // Arithmetic 
    let add = a + b;
    let subtraction = a - b; 
    let multiplication = a*b;
    let division = a/b;

    println!("{} {} {} {}",add,subtraction,multiplication,division)
}