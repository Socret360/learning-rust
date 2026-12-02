use rand::seq::SliceRandom; // rand is a random number generation library in Rust
use rand::thread_rng;

fn main() {
    let fruit = [
        "Orange",
        "Fig",
        "Pomegranate",
        "Cherry",
        "Apple",
        "Pear",
        "Peach",
    ];

    let mut rng = thread_rng();
    let chosen = fruit.choose(&mut rng);

    match chosen {
        Some(c) => println!("chosen: {}", c),
        None => println!("fruit is empty"),
    }
}
