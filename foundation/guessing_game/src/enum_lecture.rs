use std::net::{Ipv4Addr, Ipv6Addr};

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
    Quarter(UsState)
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
        }
    }
}