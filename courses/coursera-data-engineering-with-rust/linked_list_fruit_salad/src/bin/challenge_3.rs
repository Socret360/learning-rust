use rand::seq::SliceRandom; // rand is a random number generation library in Rust
use rand::thread_rng;
use std::collections::LinkedList;

fn print_salad(fruit: &LinkedList<&str>) {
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

    // Print out the fruit salad
    print_salad(&fruit);

    let mut user_input = String::new();
    println!("Enter the index to remove: ");
    std::io::stdin()
        .read_line(&mut user_input)
        .expect("Cannot read user input");

    let index: usize = match user_input.trim().parse() {
        Ok(num) => {
            if num >= fruit.len() {
                println!("index must be smaller than {}", fruit.len());
                return;
            }

            num
        }
        Err(_) => {
            println!("please enter a valid index");
            return;
        }
    };

    let mut tail = fruit.split_off(index);
    let Some(removed) = tail.pop_front() else {
        println!("tail is empty");
        return;
    };

    fruit.append(&mut tail);
    println!("removed: {}", removed);
    print_salad(&fruit);
}
