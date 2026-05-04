use std::cmp::Ordering;
use std::io::{self, Write};
use rand::Rng;
use colored::Colorize;

const TITLE: &str = "GUESS THE NUMBER";

fn main() {
    println!("{}", TITLE.red());
    
    // Dynamic underline
    for n in 0..TITLE.len() {
        print!("{}", "-".red());
        io::stdout().flush().unwrap();
    }
 
    let secret_number = rand::thread_rng().gen_range(1..=20);
    
    // Gameplay loop
    loop {   
        print!("{}", "\nPlease input your guess: ".green());
        io::stdout().flush().unwrap();
        
        let mut guess = String::new();
        
        io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");
        
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        
        println!("You guessed: {guess}");
        
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("{}", "Too small!".purple()),
            Ordering::Greater => println!("{}", "Too big!".purple()),
            Ordering::Equal => {
                println!("{}", "You win!".purple());
                break;
            }
        }
    }
}
