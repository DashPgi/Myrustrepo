
enum Genre {
    History,
    Fantasy,
    Funny,
    Biography,
    Love,
    Horror,
}
struct Book {
    Name : String,
    Price : i32,
    genre : Genre,
}
fn main() {
    let Mybook = Book{
        Name : String::from("2 Gharn Sokoot"),
        genre : Genre::History,
        Price : 500,
    };

    println!("{}",Mybook.genre);
}