struct User {
    username: String,
    is_active: bool,
    email: String,
    sign_in_count: u64
}

// Tuple struct
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);

// unit like structs
struct AlwaysEqual;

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

    // println!("user {}", user.username); this will not work because newuser has moved the value to user3.
    println!("user 2 {}", user2.username);
    println!("user 3 {}", user3.username);

    /* Creating different types with Tuple structs */
    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);
    println!("Color: {}, point: {}", black.0, origin.2);
    // To destructre a struct tuple you have to do this
    let Point(a1, a2, a3) = origin;
    println!("Destructured Tuple: {}, {}, {}", a1, a2, a3);

    // unit like struct
    // this is basically a tag and holds no data. Later with traits
    let subject = AlwaysEqual;

    /*
     * Finally just remember this that in struct declaration first we did not use &str and used String instead.
     * This is because we want struct to have the ownership as long as struct is in the play.
     * We can pass &str reference as well but for that we need to use lifetime.
     * As of now if you try to store reference it will not be possible and Without lifetimes, the compiler rejects it (compile error, not a runtime panic). 
     */

    example_struct();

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

#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    // we can give same self variable name for method
    fn width(&self) -> bool {
        self.width > 0
    }

    fn can_hold(&self, another: &Rectangle) -> bool {
        self.width > another.width && self.height > another.height
    }

    // Associate function
    fn square(size: u32) -> Self {
        Self { width: size, height: size }
    }
}

// Example struct program to understasnd when we need to use Struct
fn example_struct() {
    let width1 = 32;
    let height1 = 60;

    println!(
        "The are of rectable is {} square pixels - v0",
        area(width1, height1)
    );

    // The above code does well but look at the area function, we were supposed to calculate one rectangle but we give two parameters and no were its mentioned they are related. 
    // To make it more readable and management to group height and width.

    let rec1 = (30, 50);
    println!(
        "The are of rectable is {} square pixels - v1",
        area1(rec1)
    );

    // The above example is better but in a sense less clearer as we are not using indexes which is not good, mixing values might be a problem for other scenarios lets say if you want to draw the rectangle.
    let rec2 = Rectangle {
        height: 50,
        width: 32
    };

    println!(
        "The are of rectable is {} square pixels - v2",
        area2(&rec2)
    );

    /*
     * If you wanted to print entire struct in print macro, you need to give like this below
     * And in struct you have to derive Debug 
     */
    println!("Rectangle struct debug mode: {rec2:?}");
    let scale = 2;
    let rect = Rectangle {
        width: dbg!(scale * 30),
        height: 50
    };
    dbg!(&rect);

    /*
     * Method
     * Method is a function that is associated with a struct.
     * We can define method inside struct or outside struct.
     * The main difference is that method is associated with a struct and function is not.
     * Now if you see we implemented area method for the struct directly
     */
    let ret = Rectangle {
        width: 30,
        height: 40
    };
    println!(
        "This is method demo for Rectangle usecase and result is: {}",
        ret.area()
    );

    if ret.width() {
        println!("The rectangle has a non zero width and it is: {}", ret.width);
    }

    /*
     * Operator?
     * In C/C++ we use . for owned methods and -> for methods on the pointer.
     * It's more like if you hold the object call using . or ->, this is referencing and dereferencing.
     * Rust does this automatically for you, you do not have -> in rust, instead we just use . for all the callings
     * eg: ret.area(); - even if area takes &self Rust borrows automatically
     * (&ret).area() - also works but you rarely need to write this as the above example takes care of things
     * */ 

    //  Multiple Parameters in Methods
    let ret1 = Rectangle {
        width: 100,
        height: 90
    };

    let ret2 = Rectangle {
        width: 120,
        height: 190
    };

    let ret3 = Rectangle {
        width: 20,
        height: 30
    };

    println!(
        "Can Ret1 hold Ret2: {}", ret1.can_hold(&ret2)
    );

    println!(
        "Can Ret1 hold Ret3: {}", ret1.can_hold(&ret3)
    );

    // Associated Function
    // Associated function are those who do not have &self, and can be called using ::
    let associate_func = Rectangle::square(32);
    println!("Associate function: Width - {}, Height - {} and total - {}", associate_func.width, associate_func.height, associate_func.area());

    // And just for a note, you can create multiple impl for a struct, for example can_hold could have been in another impl for same struct.


}

// v0
fn area(width: u32, height: u32) -> u32 {
    width * height
}

// v1
fn area1(dimension: (u32, u32)) -> u32 {
    dimension.0 * dimension.1
}

// v2
fn area2(rectangle: &Rectangle) -> u32 {
    rectangle.width * rectangle.height
}