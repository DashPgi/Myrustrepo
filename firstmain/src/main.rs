fn main()
{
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