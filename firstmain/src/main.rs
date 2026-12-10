fn main()
{
    let tup : (i32,f64) = (2,10.2);

    let (x,y) = tup;

    let first_element = tup.1;
    println!("here is x = {x}, y = {y}, first_element = {first_element}");
}