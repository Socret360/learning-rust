use rand::seq::SliceRandom; // rand is a random number generation library in Rust
use rand::thread_rng;
use std::collections::LinkedList;

fn main() {
    let mut fruit: LinkedList<&str> = LinkedList::new();
    fruit.push_back("Arbutus");
    fruit.push_back("Loquat");
    fruit.push_back("Strawberry Tree Berry");

    // Scramble (shuffle) the fruit
    let mut rng = thread_rng();
    let mut fruit: Vec<_> = fruit.into_iter().collect();
    fruit.shuffle(&mut rng);

    // Convert it back to LinkedList
    let mut fruit: LinkedList<_> = fruit.into_iter().collect();

    // Add fruits to the both ends of the list after shuffling
    fruit.push_front("Pomegranate");
    fruit.push_back("Fig");
    fruit.push_back("Cherry");

    let mut user_input = String::new();
    std::io::stdin()
        .read_line(&mut user_input)
        .expect("Cannot read user input");

    match user_input.trim().split_once(' ') {
        Some((index, new_fruit)) => {
            let pos = match index.parse() {
                Ok(num) => {
                    if num > fruit.len() {
                        println!("Please enter a valid position");
                        return;
                    }

                    num
                }
                Err(_) => {
                    println!("Please enter a valid position");
                    return;
                }
            };
            let mut tail = fruit.split_off(pos);
            fruit.push_back(new_fruit);
            fruit.append(&mut tail);
        }
        _ => {
            println!("Please enter a valid input");
            return;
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
}
