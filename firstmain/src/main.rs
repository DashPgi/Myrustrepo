struct Admin {
    name : String,
    age : i32,
}
fn main(){
    let adminstrator = Admin{
        name : String::from("Parsa"),
        age : 00,
    };
    println!("admin name : {}", adminstrator.name);
}
