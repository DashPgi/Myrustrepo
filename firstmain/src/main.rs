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
