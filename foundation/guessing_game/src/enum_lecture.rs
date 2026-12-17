use std::{io::ErrorKind::Other, net::{Ipv4Addr, Ipv6Addr}, os::macos::raw::stat};

enum IpAddrKind {
    V4,
    V6
}

enum IpAddrKindV2 {
    V4(String),
    V6(String),
}

enum IpAddrKindV3 {
    V4(u8, u8, u8, u8),
    V6(String),
}

#[derive(Debug)]
enum IpAddrKindV4 {
    V4(Ipv4Addr),
    V6(Ipv6Addr),
}

struct IpAddr {
    kind: IpAddrKind,
    address: String
}

enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32)
}

impl Message {
    fn call(&self) {}
}

#[derive(Debug)] // so we can inspect the state in a minute
enum UsState {
    Alabama,
    Alaska,
    // --snip--
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
    Token(i32)
}

// Happy path with let..else
impl UsState {
    fn existed_in(&self, year: u16) -> bool {
        match self {
            UsState::Alabama => year >= 1819,
            UsState::Alaska => year >= 1959
        }
    }
}



pub fn enum_lecture() {
    /*
     * Enum are similar to other programming langugae
     * Enum says the value is one of the possible set of values.
     * Struct holds fields and data.
     */
    // We are just assigning a type and not holding a value for enum
    let four = IpAddrKind::V4;
    let six = IpAddrKind::V6;
    // Passing enum values through function
    route(IpAddrKind::V4);

    // We can try things with the struct above
    let home = IpAddr {
        kind: IpAddrKind::V4,
        address: String::from("127.0.0.1")
    };

    let office = IpAddr {
        kind: IpAddrKind::V6,
        address: String::from("::1")
    };

    // Now we hold the type and data both using the combination of enum and struct
    // But holding data using enum would be more concise.
    let home1 = IpAddrKindV2::V4(String::from("127.0.0.1"));
    let office1 = IpAddrKindV2::V6(String::from("::1"));
    // In the above example each enum also constructs a function when you call V4() which becomes a function with a type string
    
    // Enum has another advantage of using over struct
    let home3 = IpAddrKindV3::V4(127, 0, 0, 1);
    let office2 = IpAddrKindV3::V6(String::from("::1"));

    // IP address is so common that we have a defined library to it.
    let home4 = IpAddrKindV4::V4(Ipv4Addr::new(127, 0, 0, 1));
    let office4 = IpAddrKindV4::V6(Ipv6Addr::new(0, 0, 0, 0, 0, 0, 0, 1));
    println!("{:?}", home4);
    println!("{:?}", office4);

    // Enum can be used in more ways, look into Message Enum example
    let m = Message::Write(String::from("Hello"));
    m.call();

    let some_number: Option<i32> = Some(5);
    let some_char: Option<char> = Some('e');
    let absent_number: Option<i32> = None;
    /*
     * In the above example, Rust does not have a null value that could create a billion dollar issue. 
     * Instead Rust has something called None, which simple says if the value is Absent or Present
     * The difference is that Rust once you have None with Option, will force you to work on a check to make sure you handle when data is not available.
     * Option actually solves a billion dollar mistake by Tony Hoare who invented null.
     * We use match with Option type. 
     * match has arms — each pattern => code is one arm
     */

    let a = value_in_cents(Coin::Quarter(UsState::Alaska));
    println!("Value of cent is {a}");

    /* The above example of powerful match control flow construct, now lets see how to use this with option */
    match plus_one(Some(12)) {
        Some(i) => println!("The value that matched is {i}"),
        None => println!("The value is absent")
    };

    // if let and let..else are shortcuts for match
    let config_max = Some(3u8);
    match config_max {
        Some(m) => println!("{m}"),
        _ => ()
    }
    // We wrote unwanted boilerplate just because of None pattern, which is quite unwanted for our case as we are doing nothing with the None.
    // So we have if let to make things better
    if let Some(m) = config_max {
        println!("This is if let val {m}");
    } // this runs only if value matches the pattern, but you loose match skills to force you from handling None pattern.

    // we can also use else with if let eg..
    let mut count = 0;
    let coin = Coin::Quarter(UsState::Alabama);
    // let coin = Coin::Penny;
    match coin {
        Coin::Quarter(ref state) => println!("State quarter from {state:?}!"),
        _ => count += 1,
    }
    println!("This is the count {count}");
    // with if let this can be written like this 
    if let Coin::Quarter(ref state) = coin {
        println!("If let varient of State quarter from {state:?}")
    } else {
        count += 1
    }
    println!("This is the count of If let {count}");

    match describe_state_quortor(&coin) {
        Some(x) => println!("{x:?}"),
        _ => ()
    };


}

fn route(_ip_kind: IpAddrKind) {}

fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1)
    }
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("State quarter from {:?}!", state);
            25
        },
        _ => { // we can use _ to match all other values or we can use other to match specific values
            println!("Other coin value is 0");
            0
        },
    }
}

fn describe_state_quortor(coin: &Coin) -> Option<String> {
    /* -- Example 1
    if let Coin::Quarter(state) = coin {
        if state.existed_in(1992) {
            Some(format!("{state:?} is pretty old for america"))
        } else {
            Some(format!("{state:?} is relatively new"))
        }
    } else {
        println!("Nothing");
        None
    }
     */
    // The above code gets the job done but imagie if you have lots of complex calculations, we have a easier way
    /* Example 2
    let state = if let Coin::Quarter(state) = coin {
        state
    } else {
        return None;
    };

    if state.existed_in(1900) {
        Some(format!("{state:?} is pretty old, for America!"))
    } else {
        Some(format!("{state:?} is relatively new."))
    }
     */
    // This is annoying as one branch produces a value and other returns the value.
    // To fix this we have let..else
    let Coin::Quarter(state) = coin else { return None };
    if state.existed_in(1990) {
        Some(format!("{state:?} is pretty old, for America!"))
    } else {
        Some(format!("{state:?} is relatively new."))
    }

}