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
    type Int64 = i64;
    let y : Int64 = 6;
    println!("y is {y}");


    // Type Suffix
    let z : i64 = 6i64;
    // or
    let z2 : i64 = 6_i64;
    println!("z is {z} and z2 is {z2}");


    // Mutability
    let mut ab : i64 = 10;
    println!("ab is {ab}");
    ab = 20;
    println!("ab is now {ab}"); 


    // Scope
    {
        let c = 30;
        println!("c is {c}");
    }
    // println!("c is {c}"); // error: cannot find value `c` in this scope

    // Constant
    const MAX_POINTS : u32 = 100_000;
    println!("MAX_POINTS is {MAX_POINTS}");
    println!("PI is {PI}");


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
    std::io::stdin().read_line(&mut input).expect("Failed to read line");
    println!("You entered: {input}");

    println!("Enter a number: ");
    let mut number_input : String = String::new();
    std::io::stdin().read_line(&mut number_input).expect("Failed to read line");
    // Convert the string to a number. trim() removes whitespace and the newline.
    let input_number : i32 = number_input
    .trim()
    .parse()
    .expect("Please type a number!");
    println!("You entered: {input_number}");

    second();
}

fn second(){
    println!("second function call it");
}