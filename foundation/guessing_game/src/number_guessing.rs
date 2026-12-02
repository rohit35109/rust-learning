use std::io;

use rand::prelude::*;
use std::cmp::Ordering;

pub fn number_guessing() {
    println!("Welcome to number guessing game");

    loop {
        let secret = get_ran_num();
        println!("We have picked a number between 1 to 100 randomly.");
        
        user_guessing_number(secret);
        
        println!("Press Enter to start again. Or type exit: ");
        let mut user_input = String::new();
        io::stdin().read_line(&mut user_input).expect("Failed to read input");
        let user_input = &user_input.trim().to_lowercase();
        match user_input.as_str() {
            "exit" => {
                println!("Thank you for playing.");
                break;
            },
            _ => continue
        }
    }
}

fn user_guessing_number(secret: i32) {
    let mut attempt: i32 = 0;
    loop {
        println!("Guess the number: ");
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");
        let input: i32 = match input.trim().parse() {
            Ok(num) => num,
            Err(_err) => {
                println!("Entered input is not a number");
                continue;
            }
        };

        match input.cmp(&secret) {
            Ordering::Less => println!("Guessed number is smaller"),
            Ordering::Greater => println!("Guessed number is larger"),
            Ordering::Equal => {
                println!("Congratulations guessed number is correct after {attempt} attempts.");
                break;
            }
        }

        attempt += 1;
    }
}

fn get_ran_num() -> i32 {
    return rand::rng().random_range(1..100);
}
