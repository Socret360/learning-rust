use rand::seq::SliceRandom; // rand is a random number generation library in Rust
use rand::thread_rng;
use std::io;
fn main() {
    let mut num_fruit = String::new();
    io::stdin()
        .read_line(&mut num_fruit)
        .expect("Cannot read user input");

    let mut rng = thread_rng();

    let num_fruit_int: usize = match num_fruit.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Please input a valid number");
            return;
        }
    };

    let fruit = [
        "Orange",
        "Fig",
        "Pomegranate",
        "Cherry",
        "Apple",
        "Pear",
        "Peach",
    ];

    let mut salad: Vec<&str> = Vec::new();
    let selected: Vec<&&str> = fruit.choose_multiple(&mut rng, num_fruit_int).collect();

    salad.extend(fruit);
    salad.extend(selected);

    salad.shuffle(&mut rng);

    for (i, item) in salad.iter().enumerate() {
        if i == salad.len() - 1 {
            println!("{}", item);
        } else {
            print!("{}, ", item);
        }
    }
}
