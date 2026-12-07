fn main(){
    mut let inputa : String = String::new();
    mut let inputb : String = String::new();

    std :: io :: stdin.read_line(&mut inputa);
    std :: io :: stdin.read_line(&mut inputb);

    mut let a : i32 = inputa.trim().parse().expect("error");
    mut let b : i32 = inputb.trim().parse().expect("error");

    // Arithmetic 
    let add = a + b;
    let subtraction = a - b;
    let multiplication = a*b;
    let division = a/b;


}