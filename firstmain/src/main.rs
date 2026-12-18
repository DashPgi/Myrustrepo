struct rectangle{
    width : i32,
    height : i32,
}
impl rectangle {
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
    let rect = rectangle{
        width : 2,
        height : 3,
    };
    // let area = area(rect);
    let area = rect.area();
    let prim = rect.area()
    println!("masahat : {area} and mohit ; {prim}");
}
