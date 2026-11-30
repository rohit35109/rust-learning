use std::io;

const MAX_TRIES: u32 = 2;

pub fn recall_warmup() {
    println!("Enter the student name: ");
    let mut student_name = String::new();
    io::stdin()
        .read_line(&mut student_name)
        .expect("Failed to read line");
    let student_name: usize = student_name.trim().len();

    print!("Enter a number between 1 to 365: ");
    let mut random_year_input: String = String::new();
    io::stdin().read_line(&mut random_year_input).expect("Failed to get input");
    let random_year_input: u32 = match random_year_input.trim().parse() {
        Ok(num) => num,
        Err(_) => 0
    };
    println!("{random_year_input}");

    let label = if student_name > 10 { "big" } else { "small" };
    let tup_val = (3, label);
    let array_val = [label; 5];
    let result = tup_val.0;
    println!("{result}");
    for (i, element) in array_val.iter().enumerate() {
        println!("Array val in {i} is {element}")
    }

    let output = double(10);
    println!("{output}");

    let double_closure = |x: u32, y: u32| x * y;
    let output_for_closure = double_closure(10, 20);
    println!("{output_for_closure}");

    let mut counter: u32 = 0;
    loop {
        println!("{counter}");
        if counter >= MAX_TRIES {
            break;
        }
        counter += 1;
    }

    // or using for
    for element in 1..=MAX_TRIES {
        println!("This is for {element}");
    }

    println!("{}", "literal");
    let mut s = String::from("owned");
    s.push_str("!");
    println!("{s}");

    
}

fn double(x: u32) -> u32 {
    x * MAX_TRIES
}
