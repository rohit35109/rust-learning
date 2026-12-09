struct User {
    username: String,
    is_active: bool,
    email: String,
    sign_in_count: u64
}

pub fn struct_class() {
    /*
     * Struct is more like a tuple its just that it has more features.
     * The order of how you map data is not needed as we use the property name itself 
     * Do not confuse this with interface, struct is more like an object that holds data itself not just the blueprint of the object
     */
    let user = User {
        username: String::from("Rohit Dubey"),
        email: String::from("rkd35109@gmail.com"),
        is_active: true,
        sign_in_count: 40
    };

    // user.email = String::from("rkd35109@gmail.com"); // this can be done if user is mutable.

    println!("User: {}, and his email: {}", user.username, user.email);
    // println!("{name}, {email}", 
    //     name = user.username, 
    //     email = user.email); // this is called named style

    let new_user = build_user(String::from("rkd35109@gmail.com"), String::from("RKD"));
    println!("New user {}", new_user.username);

    // If you want to update user you might do this but rust struct has a update_syntax .. feature to update without needing to map one by one
    let user2 = User {
        email: String::from("new@gmail.com"),
        username: user.username,
        sign_in_count: user.sign_in_count,
        is_active: user.is_active
    };
    // with update_syntax, remember does this the value is moved from previous variable to this
    let user3 = User {
        email: String::from("new2@gmail.com"),
        ..new_user
    };
}

/**
 * Now this function lets you return User type with its values.
 * Good that our parameter name and mapped property is same but it is also confusing for larger fields and may be annoying/tidious
 * Like JS we can just write the property name if its same as the required name, rust takes care of mapping and this is called Init shorthand
 */
fn build_user(email: String, username: String) -> User {
    // User {
    //     email: email,
    //     username: username,
    //     is_active: false,
    //     sign_in_count: 12323
    // }
    User {
        email,
        username,
        is_active: false,
        sign_in_count: 12323
    }
}