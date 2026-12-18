struct rectangle{
    width : i32,
    height : i32,
}
// fn area(width : i32,height : i32) -> i32{
//     width * height
// }
fn area(Rectangle: rectangle) -> i32{
    Rectangle.width * Rectangle.height
}
fn main(){
    let rect = rectangle{
        width : 2,
        height : 3,
    };
    let area = area(rect);

    println!("area : {area}");
}
impl Rectangle {
    
}