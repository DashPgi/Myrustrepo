const PI : f64 = 3.14;

fn main() {
    
    // Print Hello World
    println!("Hello, world!");

    // Variables
    let x = 5 ;
    let str : &str = "salam";
    println!("x is {x}");
    println!("{}" , x);
    println!("str is {str}");

    // Type Aliases
    type int64 = i64;
    let y : int64 = 6;
    println!("y is {y}");


    // Type Suffix
    let z : i64 = 6i64;
    // or
    let z2 : i64 = 6_i64;
    println!("z is {z} and z2 is {z2}");


    // Mutability
    let mut ab : i64 = 10;
    ab = 20;
    println!("ab is {ab}"); 


    // Scope
    {
        let c = 30;
        println!("c is {c}");
    }
    // println!("c is {c}"); // error: value borrowed after move

    // Constant
    const MAX_POINTS : u32 = 100_000;
    println!("MAX_POINTS is {MAX_POINTS}");


    // I/O
    println!("Enter your name: ");
    let mut input : String = String::new();
    /* 
    std => standard library
    io => input/output
    stdin => standard input
    read_line => read a line from the standard input
    println! => print a line to the standard output
    */
    // lib.cat.fun() in python => lib :: cat :: fun()
    // std :: io :: stdin().read_line(&mut input).expect("Failed to read line");
    println!("You entered: {input}");

    let fix_input = input.split(" "); // ignore the space and newline characters
    // For convert Strings to another var's type
    let input_number : i32 = input
    .trim() // Remove the whitespace and newline characters
    .parse() // Convert the string to the another var's type
    .expect("Please type a number!"); // If the conversion fails, the program will panic
    println!("You entered: {input_number}"); // Print the number

    second();
}

fn second(){
    println!("second function call it");
}
/*
------------- Another part
*/

fn main(){

  let mut input : String = String::new();

  std :: io :: stdin().read_line(&mut input);
  let mut x : i32 = input.trim().parse().expect("error");

  secondfun(x);
}

fn secondfun(mut x : i32 ){
  x += 5;
  println!("{}",x)
}