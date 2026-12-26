### [Rust Playground (Online Compiler)](https://play.rust-lang.org/?version=stable&mode=debug&edition=2021&gist=e8f41c82b3474d3f3c8b57bc0e72ecc4)
### [Rust Documentation](https://doc.rust-lang.org/stable/book/ch03-01-variables-and-mutability.html)

# Why Rust?
- For performance
- For memory efficiency
- For memory safety

**Programmers' duties:**
- Memory leaks
- Dangling pointers
- Use after free
- Buffer overflow
- Data races

## How can Rust manage that?
### Ownership
### Borrowing
### Lifetimes

## And at the end:
Problem | Concepts | Rust
-- | -- | --
Memory leaks | Failure to release memory | largely managed, but not entirely impossible
Dangling pointers | References to invalid memory | are controlled by the borrow checker
Use-after-free | Accessing memory after it has been freed | is prevented in safe Rust code
Buffer overflows | Out-of-bounds buffer access | is checked during standard operations
Data races | Inconsistent concurrent access | is prevented in safe Rust code

## Extensions
- Rust-analyzer
- Better comments

## Cargo
Cargo is Rust's build system and package manager **(like pip for Python)**.

Cargo | pip / Python
--- | ---
cargo add crate_name | pip install package
cargo run | python file.py
cargo build | build an executable
cargo check | check the code without building a full executable

#### Create a new default package
```
cargo new foldername
```

#### Build an executable file
```
cargo build
```

#### Run the program
```
cargo run
```

# Variables and Data Types
```rust
let name: Type = value;
```
An integer literal with no type defaults to `i32`. A float literal defaults to `f64`.

### Variable types
Type | Size | Code | Typical use
--- | --- | --- | ---
Int | 8 bit | i8 | very small signed numbers
Int | 16 bit | i16 | small signed numbers
Int | 32 bit | i32 | default integer
Int | 64 bit | i64 | large signed numbers
Unsigned | 8 bit | u8 | bytes
Unsigned | 16 bit | u16 | small counts
Unsigned | 32 bit | u32 | counts and constants
Unsigned | 64 bit | u64 | large counts
Unsigned size | pointer size | usize | indexes and lengths (`array.len()`)
Signed size | pointer size | isize | signed pointer-sized numbers; `usize` is the usual choice
Float | 32 bit | f32 | smaller float
Float | 64 bit | f64 | default float
Bool | 1 byte | bool | `true` or `false`
Char | 4 byte | char | one Unicode character, written `'a'`
String | growable | String | owned text that can grow
String slice | reference | &str | borrowed text, including `"literals"`

### Difference between strings
`String` = owned text
```rust
let owned: String = String::from("test");
```

`&str` = reference / slice. A string literal is already an `&str`.
```rust
let text: &str = "test";
let text = "test"; // same type: &str

let borrowed: &str = &owned;
```

### Type aliases
Type aliases allow you to create a new name for an existing data type using the `type` keyword. The name uses CamelCase.
```rust
type Int64 = i64;

let y: Int64 = 6;
```

### Type suffix
```
let name = value_type;
```

### Case sensitive
Item | Convention
-- | --
Crates | snake_case (but prefer a single word)
Modules | snake_case
Types | CamelCase
Traits | CamelCase
Enum variants | CamelCase
Functions | snake_case
Methods | snake_case
General constructors | new or with_more_details
Conversion constructors | from_some_other_type
Local variables | snake_case
Static variables | SCREAMING_SNAKE_CASE
Constant variables | SCREAMING_SNAKE_CASE
Type parameters | concise CamelCase, usually a single uppercase letter: T
Lifetimes | short, lowercase: 'a

### Mutability
In Rust, variables are **immutable** by default.
```rust
let a = 5;
// a = 10; // error: cannot assign twice to immutable variable

let b = 5;
// b = 10; // error: `b` is immutable

// instead

let mut c = 5;
c = 10;
```

## Constants
```rust
const MAX_POINTS: u32 = 100_000;
// const NAME: Type = value;
```
*You cannot assign a value to a const without specifying its type.*

## Shadowing
Shadowing means a new `let` with the same name hides the old binding. You can change the value or even the type.
```rust
let x: i32 = 5;
let x: i64 = 1100;
```

#### Mutability and shadowing
Mutability | Shadowing
-- | --
Can change var_value | Can change var_value
Can't change var_type | Can change var_type


# I/O
Input and output in Rust:
```
    use std::io;

    let mut input: String = String::new();
    // Because we don't know the value

    std::io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    println!("You entered: {input}");
```

***`&mut input`:** means the reference is mutable.*

***`mut input`:** means the variable is mutable.*

### Convert strings to another variable's type
`read_line` keeps the newline, so `trim()` removes it before parsing.
```rust
let number: i32 = input
    .trim()
    .parse()
    .expect("Please type a number!");
println!("You entered: {number}");
```

# Operators

### Arithmetic
```
// Add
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
a /= b
```

### Relational
```
// Eq
a == b
a != b

a < b;
a > b;
a <= b;
a >= b;
```

### Logical
These work on `bool`.
```rust
a && b; // and
a || b; // or
!a;     // not
```

### Bitwise
These work on integers, one bit at a time.
```rust
a & b; // and
a | b; // or
a ^ b; // xor
```

# Functions
```
fn namefunction(param){
    condition
}
```

How do you call another function?
```
// main function
fn main(){
    println!("hello World");

    // call another function
    second();
}

// second function
fn second(){
    println!("second function call it")
}
```

### Multiple parameters
```
fn main(){
    second(24,'h')
}
fn second(mut value : i32, mut time : char){
    println!("time : {value}{time}");
}
```

# Control flow

### if expressions
```
if condition {
    statement;
}
else if condition {
    statement;
}
else {
    statement;
}
```
or
```
let flag = true;
let number = if flag {statement} else {statement};
```
### Match
Rust has an extremely powerful control flow construct called match that allows you to compare a value against a series of patterns and then execute code based on which pattern matches (*Like `Switch` In another PL*)

```
let var = value;
match var {
    condition1 => {statement}
    condition2 => {statement}
    condition3 => {statement}
    condition4 => {statement}
    condition5 => {statement}
    _  => {statement} // Like Else in if expressions
}
```

### Loop expressions
#### Loop
- *Non-conditional*
- Infinite loop, until `break`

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

### Loop labels
**We can give names to loops.**
```
'first_loop: loop {}
```

### For
- Step-conditional
- Iterator
```
// limit with a specific number
for i in 1..5 {
    // 1 to 4, use 1..=5 to include 5
    println!("{i}");
}
```
```
// use the value of an array
let number = [1,2,3,4,5];
for i in number {
    println!("{i}");
}
```
```
// use a reference to each value
for i in number.iter() {
    println!("{i}");
}
```
```
// use the index of an array
for i in 0..number.len() {
    println!("{i}: {}", number[i]);
}
```
```
// change the values of an array
let mut number = [1,2,3,4,5];
for i in number.iter_mut() {
    *i += 5;
}
println!("{:?}", number);
```

# Compound variables
### Arrays
- Repeatable
- Same types
```
    let my_array: [type; length] = [v1, v2, v3];
```

### Tuple
- Different types
```
let tup : (type,type,type) = (value,value,value);

let (x, y, z) = tup;
```

***Destructuring** = unpacking its elements into separate variables.*

# Ownership
### Rules:
- Each value in Rust has an owner.
- There can only be one owner at a time.
- When the owner goes out of scope, the value will be dropped.

### Owner and variables
```
let x = 2;
let y = x; // i32 is Copy, so the value is copied

println!("{}",x); // 2
println!("{}",y); // 2

let s1 = String::from("test");
let s2 = s1; // String is not Copy, so ownership moves

// println!("{}",s1); // invalid
println!("{}",s2); // test

--------------

{
    let x = 2;
    println!("{}",x); // 2
}
// out of {}
println!("{}",x); // invalid
```

### Stack and heap
- **Stack**: fixed-size values such as `i32`, `bool` and `char`. Very fast.
- **Heap**: data that can grow, such as the contents of a `String` or `Vec`.

### Owner and functions
```
fn main(){
    let x : String = String::from("test"); // first owner

    second(x); // ownership moves into `second`

    // println!("{}",x); // invalid: x was moved
}
fn second(x : String){
    println!("{}",x);
}
```

# Borrowing
**Borrowing** in Rust allows you to access a value without taking ownership of it. It uses **references** (`&`) to let multiple parts of a program use data safely without transferring ownership or unnecessarily copying it.

### Reference
**Sign: `&Variable`**
```
let x = 12; // x is our value owner
let y = &x; // == 12, but it is a reference, and x is still the value's owner
// y is a reference to x
```

### Dereference
**Sign: `*reference`**
```
    let mut x : String = String::from("hello");
    let y = &mut x;

    *y = String::from("test");
    println!("{x}"); // test
```

### Mutable references
- References are **immutable** by default; use `&mut` to change the data.
- The original must be mutable.
- Only one active mutable reference.
- At any given time, you can have either one mutable reference or any number of immutable references.

### Dangling references
*A reference's address must not be invalid.*

# Slice 

```
let message : String = String::from("hello World!");
let slice_message : &str = &message[0..5]; // "hello"
```


# Struct
a Custom Data Type can save a lot of data with different 
- *are similar to tuples*
**Field Access** : for Field Access must use `.` (*Like Tuples*)
```
struct User {
    username : String,
    age : i32,
    alive : bool,
}
// user1 is an instance of User
println!("{}", user1.username);
println!("{}", user1.age);
println!("{}", user1.alive);
```
Type of Struct : 
- Named-Field Struct
    - Field have name.
    ```
    struct User {
    name: String,
    age: u32,
    }
    ```
- Tuple Struct
    - Like list or tuple field have index and 
    no name!
    ```
    struct Point(i32, i32, i32);
    ```
- Unit Struct
    - No Field!
    ```
    struct Marker;
    ```
# instance 
To use a struct, you must create an instance.

```
struct User {
    username: String,
    age: u32,
    active: bool,
}

fn main() {
    // instance 
    let user1 = User {
        username: String::from("Parsa"),
        age: 21,
        active: true,
    };
}
```

# Implementation Block
It is used for defining behaviors (*methods*), *associated functions*, and *implementing traits* for a data type **(structs and enums)**

```
impl StructName {
    fn method(&self) {}
    fn associated_function() {}
}

// traits are defined outside, then implemented
impl TraitName for StructName {}
```
* Methods
    * It is a function that requires an instance of a data type and typically accesses that instance using `self`, `&self`, or `&mut self`.
    ```
    impl Rectangle {
        fn area(&self) -> u32 {
            self.width * self.height
        }
        fn perimeter(&self) -> u32 {
            2 * (self.width + self.height)
        }
    }
    ```
* Associated-functions
    * It is a function that belongs to a data type, **without need to instance**
    * All functions defined within an `impl` block are associated functions. Those without `self` don't need an instance
    ```
    impl Rectangle {
        fn new(width: u32, height: u32) -> Rectangle { // also it is a constructor
            Rectangle {
                width,
                height,
            }
        }
    }
    let rect = Rectangle::new(20, 30);
    ```
* Trait
    * is a collection of rules of behaviors (methods) that defines what capabilities a type must possess
    ```
    // like an interface in OOP
    trait Shape {
    fn area(&self) -> u32;
    }
    impl Shape for Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
    }

    impl Shape for Circle {
        fn area(&self) -> u32 {
            3 * self.radius * self.radius
        }
    }
    ```

# Constructor
**Let's return to** `OOP` :
A constructor is a programming concept used to create an instance of a data structure and initialize its fields with specific values

```
    impl Rectangle {
        fn new(width: u32, height: u32) -> Rectangle { // also it is a constructor
            Rectangle {
                width,
                height,
            }
        }
    }
    let rect = Rectangle::new(20, 30);
```

# Method cascading
Method Cascading (commonly known as Method Chaining in Rust) is a programming technique in which multiple methods are called sequentially on an object or value

```
let result = " hello world "
    .trim()
    .to_uppercase()
    .replace("WORLD", "RUST");

println!("{}", result);
```

# Enum 
An Enum (Enumeration) **is a custom data type** that allows you to define a type with a fixed set of possible variant
```
enum Genre {
    History,
    Fantasy,
    Funny,
    Biography,
    Love,
    Horror,
    // also can subtype
    Other(String),
}
struct Book {
    name : String,
    price : i32,
    genre : Genre,
}
fn main() {
    let my_book = Book {
        name : String::from("2 Gharn Sokoot"),
        genre : Genre::History,
        price : 500,
    };
    let my_book2 = Book {
        name : String::from("2 Gharn Sokoot"),
        genre : Genre::Other(String::from("Jenaii")),
        price : 200,
    };
}
```

# Option
We use `Option` when a variable might or might not have a value

- `Some`
    - *When a value exists, we use Some*
    ```
    let age: Option<type> = Some(value);
    ```
- `None`
    - *When no value exists, we use None*
    ```
    let age: Option<type> = None;
    ```
Option is a **optional data type** btw

(need to train)

# Common Collection
Common Collections are data structures used to store and manage multiple values. **_Unlike arrays and tuples_**, **some collections can dynamically grow or shrink in size during program execution**
Types of : 
- Vector
    - Collection of Value's Variable
- String
    - Collection of characters
- Hashmap
    - Collection of Values with key

## Vector
**Vector allows you to store a variable number of values next to each other**

### Creating a New Vector
```
let mut name : Vec<type> = Vec::new(); // -> Create without the value
name.push(value); // -> adding new value (the vector must be mut)
// or

let name : Vec<type> = vec![v1,v2,v3]; // -> Create with value
---------------
let third : &type = &name[2];
// -> find value with index and reference
---------------
let does_not_exist = &name[100];
// If the value doesn't exist => the program will stop (panic!)

let does_not_exist = name.get(100);
// get returns an Option: None if the value doesn't exist, and the program continues
```
## String
**String is a collection of characters**
### Creating a New String
```
let string = String::new(); // Create without value
let string2 = String::from("Goodbye World"); // Create with value
let str = "hello world"; // Type = Str not String !!
let mut s = str.to_string(); // -> Convert str to String

----------
s.push_str(":/"); // Adding value 

// Or

let s2 = format!("Hello world {}", ";/");
----------
let hello = &s2[0..5]; // Slice by byte index
// panics if the index is inside a multi-byte character (e.g. Persian text)
```
## Hashmap
**Hash map allows you to associate a value with a specific key**
### Creating a New Hashmap
```
use std::collections::HashMap; // Use hash's library 

let mut score = HashMap::new(); // Create without value
score.insert(key, value); // Adding value with key


// Create with value
let mut scores = HashMap::from(
    [
        (key,value),
    ]
);

```