use rand::seq::SliceRandom;
use rand::thread_rng;

const FRUITS: [&str; 10] = [
    "Arbutus",
    "Loquat",
    "Strawberry Tree Berry",
    "Pomegranate",
    "Fig",
    "Cherry",
    "Orange",
    "Pear",
    "Peach",
    "Apple",
];

pub fn create_fruit_salad(num_fruits: usize) -> Vec<String> {
    let fruits: Vec<String> = FRUITS.iter().map(|p| String::from(*p)).collect();
    let mut rng = thread_rng();
    let mut fruits = fruits;
    fruits.shuffle(&mut rng);
    fruits.into_iter().take(num_fruits).collect()
}

pub fn try_create_fruit_salad(num_fruits: usize) -> Result<Vec<String>, String> {
    let available_num_fruits = FRUITS.len();
    if num_fruits > available_num_fruits {
        return Err(format!(
            "request {num_fruits}, only {available_num_fruits} available"
        ));
    }

    Ok(create_fruit_salad(num_fruits))
}
