use rand::seq::SliceRandom; // rand is a random number generation library in Rust
use rand::thread_rng;
use std::collections::VecDeque;
use std::io;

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

        match op.split_once(' ') {
            Some(("front", name)) => fruit.push_front(String::from(name)),
            Some(("back", name)) => fruit.push_back(String::from(name)),
            _ => {
                println!("Only insert to front and back is supported.");
            }
        }
    }

    // Print out the fruit salad
    println!("Fruit Salad:");
    for (i, item) in fruit.iter().enumerate() {
        if i != fruit.len() - 1 {
            print!("{}, ", item);
        } else {
            println!("{}", item);
        }
    }

    // let fruit: Vec<_> = fruit.into_iter().collect();
    let chosen = fruit.make_contiguous().choose(&mut rng);

    match chosen {
        Some(c) => println!("chosen: {}", c),
        None => println!("Fail to choose an element"),
    }
}
