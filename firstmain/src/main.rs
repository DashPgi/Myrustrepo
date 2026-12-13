fn main(){
    let x : String = String::from("hello");
    let y = &x;

    println!!("{x}");

    let r = *y;
    r = String::from("test");

    println!!("{r}");
    println!!("{x}");
}