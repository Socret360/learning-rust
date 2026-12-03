use std::io;

fn pig_latin(word: &str) -> String {
    let vowel = ['a', 'e', 'i', 'o', 'u'];
    let mut chars = word.chars();
    let first_char = match chars.next() {
        Some(c) => c,
        None => return String::new(),
    };
    let rest = chars.as_str();

    match vowel.contains(&first_char.to_ascii_lowercase()) {
        true => format!("{word}-hay"),
        false => {
            format!("{rest}-{first_char}ay")
        }
    }
}

fn main() {
    let mut user_input = String::new();
    io::stdin()
        .read_line(&mut user_input)
        .expect("Cannot read user input");

    let o = user_input
        .split_whitespace()
        .map(pig_latin)
        .collect::<Vec<_>>()
        .join(" ");

    println!("{}", o);
}
