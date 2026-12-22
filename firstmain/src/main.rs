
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
}
