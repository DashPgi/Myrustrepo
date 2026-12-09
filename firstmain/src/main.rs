fn main()
{
    let x = 10;
    if x > 10 {
      println!("x = 100");
    }else if x < 10{
      println!("x = 0");
    }else{
      println!("x = 10");
    }

    let flag = true;
    let number = if flag {println!("hi")} else {println!("bye")};
}