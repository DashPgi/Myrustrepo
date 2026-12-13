### [Rust Playground ( Online Compiler )](https://play.rust-lang.org/?version=stable&mode=debug&edition=2021&gist=e8f41c82b3474d3f3c8b57bc0e72ecc4)
### [Rust Documentation](https://doc.rust-lang.org/stable/book/ch03-01-variables-and-mutability.html)

# Why Rust?
- For Performance
- For Memory Efficiency
- For Memory Safety

**Programers Duties** : 
- Memory leaks
- Dangling Pointer
- Use After Free
- Buffer Overflow
- Data Race

## How rust can manage that?
### Ownership
### Borrowing 
### Lifetimes 

## And the end  : 
Problem | Concepts | Rust
-- | -- | --
Memory Leaks | Failure to release memory | largely managed but not entirely impossible
Dangling Pointers | References to invalid memory | are controlled by the Borrow Checker
Use-After-Free | Accessing memory after it has been freed | is prevented in safe Rust code
Buffer Overflows | Out-of-bounds buffer access | is checked during standard operations
Data Races |  Inconsistent concurrent access |  is prevented in safe Rust code


## Extentions
Rust-analyzer
Better comments

## Cargo
is a rust's build system and package manager **( Like pip for python )**

Cargo | pip
--- | --
cargo add | pip install
cargo run | pip file.py

#### Create New default package  
```
cargo new foldername
```
#### Build Exe file
```
cargo build
```

# Variables 
```
let name : type = value
```
### Variable types
Type | Size | Code 
---|---|---
Int | 8bit | i8
Int | 16bit | i16
Int | 32bit | i32
Int | 64bit | i64
Int | ... 
unInt | 8bit | u8
unInt | 16bit | u16 
unInt | 32 bit | u32
unInt | ... 
Float | 32bit | f32
Float | 64bit | f64
Bool | --- | bool
Char | 4Byte | char
String | --- | String
String  | --- | &str

### Different between strings 
String = Ownership (string)
```
let str : string = string::from("test")
```
&str = Reference / Slice (String literal)
```
let str = &str = "test"
-------
if ( let str = "test")
{
    == let str = &str = "test"
}
```
### Type aliases
allows you to create a new name for an existing data type using the type keyword.
```
type name = keyword;
```

### Type Suffix

```
let name = value_type;
```

### Case Sensitive !!
For  | Technic 
-- | --
Item                     |  Convention  
Crates	                 | snake_case (but prefer single word)                 
Modules                   |	snake_case                                       
Types	                    |  CamelCase                                            
Traits                    |	CamelCase                                        
Enum variants             |	CamelCase                                         
Functions               |	snake_case                                         
Methods                 | snake_case                                         
General constructors    |	new or with_more_details     
 Conversion constructors    |	from_some_other_type
 Local variables         | snake_case   
Static variables           |SCREAMING_SNAKE_CASE  
Constant variables        |	SCREAMING_SNAKE_CASE                                
Type parameters           |	concise CamelCase, usually single uppercase letter: T 
Lifetimes                  |	short, lowercase: 'a 

### Mutability
In rust variables by default are **immutable**.
```
// you can't use like this

let a = 5
a = 10

// instead 

let mut a = 5
a = 10
```

## Constant

```
const name : type = value 
```
*You cannot assign a value to a const without specifying its type*

## Shadowing 
Shadowing means a new let with the same name hides the old binding. You can change the value or even the type
```
let x : i32 = 5
let x : i64 = 1100
```

#### Mutability va Shadowing : 
mutability | Shadowing
-- | --
Can change var_value | Can change var_value
Can't change var_type | Can change var_type 

# I/O
Input and Output in Rust :
```
    let mut name : String = String.new() 
    // Cause we don't know the value

    std :: io :: stdin().read_line(&mut input)
    println!("You entered: {input}");
```

***&mut input** : Means The reference is mutable*

***mut input** : Means The Variable is mutable*

### Convert Strings to another var's type
```
    let mut number : i32 = input.trim().parse().except("error")
    println!("You entered: {input_number}"); 
```

# Operators

### Arithmetic 

```
// add
a + b 

// Subtraction
a - b  

// Multiplication
a * b

// Division
a / b
```


### Assignment 

```
// AddAssign
a += b

// SubAssign
a -= b  

// MulAssign
a *= b

// DivAssign
a /=  b
```
### Relational 
```
// Eql
a == b
a != b

// PartialOrd
a <= b 
a >= b  
a > b
a < b
```

### Logical 
```
// And => &
// Or => |
// Xor => ^
```
# Functions
```
fn namefunction(param){
    condition
}
```
how to call another functions?
```
// main function 
fn main(){
    println!("hello World");

    // call another functions
    second();
}

// second function
fn second(){
    println!("second function call it")
}
```

### multi parameters
```
fn main(){
    second(24,'h')
}
fn second(mut value : i32, mut time : char){
    println!("time : {value}{time}");
} 
```

# Controlflow

### if Expressions
```
if condition {
    statement;
}
else if condition {
    statement;
}
else{
    statement;
}
```
or
```
let flag = true;
let number = if flag {statement} else {statement}
```

### loop Expressions 
#### Loop
- *Non-conditional*
- infinitloop

```
loop {
    statement
}
```
#### While
- Gate-conditional
```
while cond {
    statement
}
```
### loop_labels
**We can give names to loops**
```
`first_loop : loop {}
```
### For
- Step-conditional
- Iterator
```
// limit with specific number
for i in 1..5{ 
    // 1..=5
     println!("{i}");
}
----------------

// use index of array
let number = [1,2,3,4,5];
for i in number{
     println!("{i}");
} 
----------------
// use value of array
for i in number.iter(){
     println!("{i}");
}
----------------
// change value of array
for i in number.iter_mut(){
    number += 5;
}
println!("{}",number)
```

# Compound Variables
### Arrays
- Repeatable
- Same-types
```
    let MyArray : [type;length] = [value];
```

### Tuple 
- Different-types
```
let tup : (type,type,type) = (value,value,value);

let (x,y,z) = type
```

***Destructuring** = It involves unpacking its elements into separate variables*

# Ownership
### Rules: 
- Each value in Rust has an owner
- There can only be one owner at a time
- When the owner goes out of scope, the value will be dropped

### Owner and variables
```
let x = 2;
let y = x;

println!("{}",x); // invalid
println!("{}",y); // 2

--------------

{
    let x = 2;
    println!("{}",x); // 2
}
// out of {}
println!("{}",x); // invalid
```
### Stack and Heap

### Owner and Functions
```
fn main(){
    let x : String = string::from("test"); // first owner

    second(x); // second owner
    
    println!("{}",x); // third owner
}
fn second(x : String){
    println!("{}",x);
}
```
# Borrowing 
**Borrowing** in Rust allows you to access a value without taking ownership of it. It uses **references** (&) to let multiple parts of a program use data safely without transferring ownership or unnecessarily copying it

### Reference
**Sign : &Variable**
```
let x = 12; // x is our value owner
let y = &x // == 12 but its reference and still x is value's owner
// y is a referenced by x
```
### Dereference
**Sign : * Reference**
```
    let mut x : String = String::from("hello");
    let y =  &x;

    let y = &mut x;
    
    *y = String::from("test");
```
### Mutable References
- References are mutable
- The original must be mutable
- Only one active mutable reference
- Reference must allows data to be modified
- At any given time, you can have either one mutable reference or any number of immutable references

### Dangling References
*Our reference address must not be invalid*