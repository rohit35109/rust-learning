use std::io;

pub fn odd_or_even_game() {
    println!("Welcome to Odd or Even Game.");
    println!("Do you want to start the game? (yes/no)");
    let mut answer: String  = String::new();
    io::stdin().read_line(&mut answer).expect("Failed to read line");
    if answer.trim().to_lowercase() == "yes" {
        start_game();
    } else {
        println!("Thank you! See you soon.");
        return;
    }
}

fn start_game() {
    loop {
        println!("Enter a number to see odd or even (0 or above):");
        let mut user_response: String = String::new();
        io::stdin().read_line(&mut user_response).expect("Failed to read");
        let user_response: i32 = match user_response.trim().parse() {
            Ok(num) => num,
            Err(_err) => {
                println!("Please type a valid number");
                continue;
            }
        };
        if user_response < 0 { 
            println!("Please use positive number to play this game.");
            continue;
        };

        let result = if user_response % 2 == 0 { "EVEN" } else { "ODD" };
        println!("The given number is: {result}.");
        println!("Type Exit to Exit this Game or Just press Enter to Continue.");
        let mut exit_response: String = String::new();
        io::stdin().read_line(&mut exit_response).expect("Failed to read");
        if exit_response.trim().to_lowercase() == "exit" {
            break;
        }
    }
}