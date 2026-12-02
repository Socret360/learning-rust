use rand::seq::SliceRandom; // rand is a random number generation library in Rust
use rand::thread_rng;
use std::collections::VecDeque;
use std::io;

fn print_salad(fruit: &VecDeque<String>) {
    println!("Fruit Salad:");
    for (i, item) in fruit.iter().enumerate() {
        if i != fruit.len() - 1 {
            print!("{}, ", item);
        } else {
            println!("{}", item);
        }
    }
}
fn main() {
    let mut fruit: VecDeque<String> = VecDeque::new();
    fruit.push_back(String::from("Arbutus"));
    fruit.push_back(String::from("Loquat"));
    fruit.push_back(String::from("Strawberry Tree Berry"));

    // Scramble (shuffle) the fruit
    let mut rng = thread_rng();
    let mut fruit: Vec<_> = fruit.into_iter().collect();
    fruit.shuffle(&mut rng);

    // Convert it back to VecDeque
    let mut fruit: VecDeque<String> = fruit.into_iter().collect();

    // Add fruits to the both ends of the queue after shuffling
    fruit.push_front(String::from("Pomegranate"));
    fruit.push_back(String::from("Fig"));
    fruit.push_back(String::from("Cherry"));

    loop {
        let mut op = String::new();
        io::stdin().read_line(&mut op).expect("Cannot read fruit");
        op = op.trim().to_string();

        if op.is_empty() {
            break;
        }

        match op.as_str() {
            "front" => {
                let p = fruit.pop_front();
                match p {
                    Some(a) => println!("Pop: {}", a),
                    None => println!("Failed to pop"),
                }
                print_salad(&fruit);
            }
            "back" => {
                let p = fruit.pop_back();
                match p {
                    Some(a) => println!("Pop: {}", a),
                    None => println!("Failed to pop"),
                }
                print_salad(&fruit);
            }
            _ => {
                println!("Only able to pop front and back is supported.");
                continue;
            }
        }
    }
}
