fn main(){

    let mut input : String = String.new();

    std :: io :: stdin().read_line(&mut input());
    let mut x : i32 = input.trim().parse();

    secondfun(x);
  }
  
  fn secondfun(mut x : i32 ){
    x += 5;
    println!("{}",x)
  }