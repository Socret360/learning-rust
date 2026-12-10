use std::process::exit;

use clap::Parser;
use cli_salad::try_create_fruit_salad;

#[derive(Parser)]
#[clap(
    version = "1.0",
    author = "Your Name <your.email@example.com>",
    about = "Number of fruits to include in the salad"
)]
struct Opts {
    #[clap(short, long)]
    number: usize,
}

fn main() {
    let opts: Opts = Opts::parse();

    // Get the number of fruits the user requested
    let num_fruits = opts.number;

    match try_create_fruit_salad(num_fruits) {
        Ok(salad) => {
            println!(
                "Created Fruit salad with {} fruits: {:?}",
                num_fruits, salad
            );
        }
        Err(e) => {
            eprintln!("{}", e);
            exit(1);
        }
    }; // Print the fruit salad in human readable format with a count of fruits used
}
