use std::io;

pub fn mini_calculator_main() {
    println!("Welcome to Mini Calculator");
    loop {
        println!("Enter your first number: ");
        let Some(left_assignment) = get_user_input() else {
            println!("Invalid number");
            continue;
        };
        println!("Enter your second number: ");
        let Some(right_assignment) = get_user_input() else {
            println!("Invalid number");
            continue;
        };
        println!("Enter operation that you want to perform (+, -, /, *) : ");
        let operation: String = get_text_input();
        let result: isize = perform_operation(left_assignment, right_assignment, operation);
        println!("Output: {result}");
        println!("Type exit to come out or press enter to continue");
        let is_exit: bool = match get_text_input().to_lowercase().as_str() {
            "exit" => true,
            _ => false
        };
        if is_exit {
            break;
        }
    }
}

fn perform_operation(x: isize, y: isize, operation: String) -> isize {
    return match operation.as_str() {
        "+" => x.checked_add(y).expect("overflow"),
        "-" => x.checked_sub(y).expect("overflow"),
        "*" => x.checked_mul(y).expect("overflow"),
        "/" => match x.checked_div(y) {
            Some(v) => v,
            None => {
                println!("Cannot divide by Zero (or overflow)");
                return 0;
            }
        },
        _ => {
            println!("Unknown operator.");
            return 0;
        }
    }
}

fn get_user_input() -> Option<isize> {
    let mut x = String::new();
    io::stdin().read_line(&mut x).ok()?;
    return x.trim().parse().ok();
}

fn get_text_input() -> String {
    let mut x = String::new();
    io::stdin().read_line(&mut x).expect("Failed to read line");
    return x.trim().to_string(); 
}