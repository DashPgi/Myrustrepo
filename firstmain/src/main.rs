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