use std::io;

pub fn program_4_6() {
    word_length();
    sum_of_numbers();
    grade_mapper();
}

fn word_length() {
    println!("Enter the text: ");
    let mut txt_input = String::new();
    io::stdin().read_line(&mut txt_input).expect("Failed to read");
    let original_length = txt_input.len();
    let trimmed_length = txt_input.trim().len();
    let label = if trimmed_length > 10 { "big" } else { "small" };
    println!("Original: {original_length}");
    println!("Trimmed: {trimmed_length}");
    println!("Label: {label}");
}

fn sum_of_numbers() {
    println!("How many numbers: ");
    let mut total_numbers = String::new();
    io::stdin().read_line(&mut total_numbers).expect("Unable to read input");
    let total_numbers: i32 = total_numbers.trim().parse().expect("Enter a valid number");

    let mut sum: i32  = 0;
    for num in 1..=total_numbers {
        println!("Enter number {num}: ");
        let mut number_input = String::new();
        io::stdin().read_line(&mut number_input).expect("Unable to read input");
        let number_input: i32 = match number_input.trim().parse() {
            Ok(n) => n,
            Err(_err) => {
                println!("Entered value is invalid. Taking it as 0");
                0
            }
        };
        sum = sum + number_input;
    }
    println!("Total sum: {sum}");
    let average = sum / total_numbers;
    println!("Average: {average}")
}

fn grade_mapper() {
    println!("Welcome to Grade Mapper. Enter marks between 1 to 100:");

    loop {
        let mut marks_input = String::new();
        io::stdin().read_line(&mut marks_input).expect("Failed to read line");
        let marks_input: i32 = match marks_input.trim().parse() {
            Ok(n) => {
                if n < 0 || n > 100 {
                    println!("Marks should be between 0 to 100. Retry");
                    continue;
                };
                n
            },
            Err(_err) => { 
                println!("Entered value is Invalid. Retry");
                continue;
            }
        };

        let grade = if marks_input >= 95 {
            "A"
        } else if marks_input >= 80 {
            "B"
        } else if marks_input >= 70 {
            "C"
        } else if marks_input >= 60 {
            "D"
        } else {
            "F"
        };

        println!("The grade for the mark {marks_input} is {grade}");
        break;
    }
}