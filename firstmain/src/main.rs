use std::collections::HashMap;

fn main(){
    let mut scores = HashMap::from(
        [
            ("reza", 10),
            ("ali", 18),
            ("amir",20),
        ]
    );
    scores.insert("ahmad",18);
    println!("{scores:?}");
}