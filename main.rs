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
    std :: io :: stdin().read_line(&mut input).expect("Failed to read line");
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
------------- Variables Types
*/
fn main(){
  // Arrays
  let myarray : [i32;3] = [0,1,2];
  let first_element = myarray[0];

  let string : String = String::from("test");
  let string2 : &Str = "test"

  println!("{}",myarray[1]);
  println!("{}",first_element);

  // Tuples
  let tup : (i32,f64) = (2,10.2);

  let (x,y) = tup;

  let first_element = tup.1;
  println!("here is x = {x}, y = {y}, first_element = {first_element}");

  // Nested-Tuple
  Nested_tuple : (i32,i64(f64,i32)) = (1,3000,(3.14,3));

  println!("here is PI= {Nested_tuple.2 .0}");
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

/*
------- operators 
*/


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

/* 
------------ Controlflow 
*/
// If Expression
fn main(){
  let y = 10;
  if y > 10 {
    println!("y = 100");
  }else if y < 10{
    println!("y = 0");
  }else{
    println!("y = 10");
  }

  let flag = true;
  let number = if flag {println!("hi")} else {println!("bye")};

  let n = 10;
  let mut x = 0;
  /*
  loop {
      x += n;
      println!("{}",x);
  }
  */
  /*
  while x != 2000 {
      x += n;
      println!("{}",x);
  }
  */

  let lop = loop {
      x += n;
      if x > 1000 {
          break x;
      }
  };
  println!("{}", lop);

}

// Match 
fn main(){
  let x : i32 = 5;

  match x {
      1 => println!("Monday"),
      2 => println!("Tuesday"),
      3 => println!("Wednesday"),
      4 => println!("Thursday"),
      5 => println!("Friday"),
      6 => println!("Saturday"),
      7 => println!("Sonday"),
      _ => println!("Invalid Day number"),
  }
}
/*
-------- loopslabels
*/
fn main()
{
'first_loop : loop{
    println!("1");
    loop{
        println!("2");
        loop{
            println!("3");
            break 'first_loop
            }
        }
    }
}
/*
------------ Ownership
*/
fn main(){
  let x : String = String::from("hello"); // first owner
  println!("{}",x);

  let x = second(x); // second owner
  println!("{}",x); // third owner
}
fn second(mut x : String) -> String{
  x.push_str(" World");

  println!("{}",x);
  x // return to main() or third owner
}


/*
------- Borrowing and references
*/
fn main(){
  let x = 12;
  let y = &x;
  println!("{}",x);
  println!("{}",y);

  println!("Address of y: {:p}", y);
  println!("Address of x (reference): {:p}", &x);


  let mut s = String::from("hello");
  println!("{s}");

  let r1 = &mut s;
  r1.push_str(" World");
  println!("{r1}");
  println!("{s}");
}

// Struct and instance
struct Color(i32,i32,i32);
struct Guest;
struct Admin {
  name : String,
  email : String,
  age : i32,
  alive : bool,
}
fn account_creator(Name : String , gmail : String , Age : i32, Living : bool) -> Admin{
  let Admin = Admin{
    name : Name,
    email : gmail,
    age : Age,
    alive : Living,
};
Admin
}
fn main(){
  let adminstrator = account_creator(String::from("Parsa"),String::from("betoche@gmail.com"),00,true);
  let black = Color(0,0,0);
  let white = color(255,255,255);
  println!("admin name : {}", adminstrator.name);
}

// impl block
struct rectangle{
  width : i32,
  height : i32,
}
impl rectangle {
  fn new(width : i32,height : i32) -> rectangle{
      rectangle{
          width,
          height,
      }
  }
  fn area(&self) -> i32{
      self.width * self.height
  }
  fn prime(&self) -> i32 {
      self.width * self.height
  }
}
// normalparam
// fn area(width : i32,height : i32) -> i32{
//     width * height
// }
// with instanceparam
// fn area(Rectangle: rectangle) -> i32{
//     Rectangle.width * Rectangle.height
// }
fn main(){
  // for Associated-function
  let afrect = rectangle::new(10, 20);

 // for methods
  let mrect = rectangle{
      width : 2,
      height : 3,
  };
  // let area = area(rect);
  let area = mrect.area();
  let prim = mrect.area();
  println!("masahat : {area} and mohit ; {prim}");
}

// Enum 

enum Genre {
  History,
  Fantasy,
  Funny,
  Biography,
  Love,
  Horror,
}
struct Book {
  Name : String,
  Price : i32,
  genre : Genre,
}
fn main() {
  let Mybook = Book{
      Name : String::from("2 Gharn Sokoot"),
      genre : Genre::History,
      Price : 500,
  };
}

// Match + Enum 
enum Coin {
  Penny,
  Nickel,
  Dime,
  Quarter,
}

fn value_in_cents(coin: Coin) -> u8 {
  match coin {
      Coin::Penny => 1,
      Coin::Nickel => 5,
      Coin::Dime => 10,
      Coin::Quarter => 25,
  }
}

/*
------ Common Collections
*/
// Vectors

fn main() {
  let mut v: Vec<i32> = Vec::new();
  let mut v2 : Vec<i32> = vec![1,2,3,4,5];
  v.push(7);

  let third : &i32 = &v2[2];
  let tenth = v2.get(9);
  println!("{:?}", v);
  println!("{}", third);
  // Iterating Over the Values in a Vector

  for i in &mut v2 {
      println!("{}",i);
  }
  // Another values
  enum SpreadsheetCell {
      Int(i32),
      Float(f64),
      Text(String),
  }

  let row = vec![
      SpreadsheetCell::Int(3),
      SpreadsheetCell::Text(String::from("blue")),
      SpreadsheetCell::Float(10.12),
  ];
}

// Strings

fn main(){
  let string = String::new();
  let string2 = String::from("Goodbye World"); 
  let str = "hello world";
  let mut s = str.to_string(); 
  
  s.push_str(":/");
  let S = format!("Hello world {}", ";/");
  
  println!("{}", s);
  
  let hello = &S[0..5];
  println!("{}", hello);
  }

  // Hashmap
  use std::collections::HashMap;

fn main(){
    let mut scores = HashMap::from(
        [
            ("reza", 10),
            ("ali", 18),
            ("amir",20),
        ]
    );
    scores.insert("ahmad",18);
    println!("{scores:?}");
}
