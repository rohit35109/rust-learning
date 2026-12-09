/// Ownership Rules
/// Is a set of rules that governs how Rust manages memory.
/// Some langugage keeps looking for gc, some needs you to do manually, Rust uses third way.
/// Memory is managed through system of ownership that a set of rules that compiler checks and if any rules violated the program wont compile.
/// Ownership does not slow down your program while its running.


/**
 * Stack and Heap
 * - Both are used to store data in the memory.
 * - Stack is LIFO and has a known size in the memory, means the size has to be known at the compile time
 * - Heap is unorganised and it searches for the space in the memory and can grow as needed. It allocates pointers into the memory whos size is known too.
 * - Stack eg: Plates when stacked can only be picked mostly from the top. So LIFO, and is fast as memory knows where the data is.
 * - Heap eg: Allocator takes more effort to search to allocate big space from memory and it has to follow pointers and maintain a bookkeeping.
 * - Stacks memory are close to each other hence accessing data is faster, while heap because it can be far away it can be slower.
*/

/**
 * Ownership Rules
 * - Each value in rust has an owner.
 * - THere can only be one owner at a time.
 * - When owner goes out of the scope the value will be dropped.
 */
pub fn ownership_rules() {
    // This is how it works in most of the language
    { // At this point s is unknown
        let s = "Hello"; // s is declared and can be used from here
        // s = "1212"; // add mut above
        println!("{s}")
        // use s
    } // s is out of scope and hence it will be removed

    /*
     * So rust calls a specific function called drop when the value goes out of the scope.
     * Drop function is defined by the standard library and it is used to free the memory of the value.
     * In below example, String::from allocates the memory on the heap and returns a pointer to it.
     * The pointer points to the memory location where the string data is stored.
     * When s goes out of scope, the heap memory that the pointer s is pointing to is no longer used.
     * Drop is called automatically and frees the memory.
     */
    let mut s0 = String::from("Hello");
    s0.push_str("Tom");
    println!("{s0}");


    // "EXAMPLE - 1"
    // So we are basically binding value 5 to x and then make a copy of it as Y.
    // x and y both equals to 5.
    // Integers are simple as known, fixed size, value 5 is pushed on stack
    let x = 5;
    let y = x;
    println!("{x} = {y}");

    /* -- MOVE --
     * Now like above we may think that below value would get copied.
     * But imagin s1 is stacked with pointer for heap, len and capacity. Capactiy is amount of space allocated for the heap and length is actual length of the value, in our case HELLO = 5.
     * Now when you make s2 = s1, it would have had same pointer. Because coping the entire heap would make things expensive if rust did it and if the heap data size is large. Hence when we do s2 = s1 the pointer maps the same heap.
     * In this case just imagine when variable is out of scope, rust calls drop and cleans up the memory and if one of this is still needed further because the heap is gone this would create a memory corruption as well as security vularabilities.
     * Hence in rust we call this as move. So when we do s2 = s1. The entire heap pointer is moved to s2 so s1 is not valid anymore.
     * 
     * In other langugage we have a concept of shallow copy and deep copy, might look similar in rust too but because we invalidate the previous value we call this as move. 
     * Now because we have just s2, when scope ends we are safe to clean up.
     * Rust will never create a deep copy automatically so its safe to say copying is inexpensive in runtime performance. In better words Move of a string is cheap, clone = deep copy can be expensive. Rust does not auto deep copy string.
     */

    let s1 = String::from("Hello");
    let s2 = s1;
    println!("{s2} world");

    /*
     * In this example s3 is first assigned with a heap but then reassigned with a new heap pointer as ROHIT.
     * Rust invalidates the previous value and rust drop will free up that invalidated heap memory.
     * So the as soon as the value gets invalidated the original string gets cleaned up with drop
     *  */
    let mut s3 = String::from("Hello");
    s3 = String::from("Rohit");
    println!("{s3}");

    /*
     * Clone 
     * When you see code, always remeber this code can be expensive.
     * Clone lets us also copy Heap along with the stack.
     * 
     * If yo see example above for integer, it would contradict what we just learnt.
     * But in that case integer is a know size is copied in stack.
     * So anything on stack is a known is easy to copy.
     * Copy is done automatically when there is no drop involved else move. This two cannot go together.
     */
    let mut c1 = String::from("Hello");
    let c2 = c1.clone();
    c1.push_str("World");
    println!("{c1} and {c2}");

    /*
     * Ownership and functions 
     * This works similar to variables above, and once moved to a function that 'z1' variable is dropped from this scope and is invalidated.
     * Integers and anything that goes on stack is just copied like before to the function.
     * 
     * We can return the ownership from the function back to the scope
     */

    let z1 = String::from("This is my");
    takes_ownershiop(z1);
    // println!("{z1}");
    let z2: u32 = 32;
    makes_copy(z2);
    println!("{z2}");
    let z3 = String::from("Rohit");
    let z3 = change_and_give_ownership(z3);
    println!("This is ownership returning back: {z3}");

    /*
     * Above example works good. But this is tedious job what if we do not want the function to take the ownership 
     * Like everytime we have to send and return to get back the ownership.
     * Lets consider this below first example for tuple. Why do you want to return y1 again just to take the ownership back?
     * This is where we have References and Borrowing.
     * So we pass the reference with & operator and we do not let function take the ownership.
     * There is also something called dereferencing which is * operator, that we will discuss later.
     * The reference that is being borrowed will not be invalidated and value cannot be modified, if you try to modify it will throw an error.
    */

    let y1 = String::from("hello");
    let (y1, _len) = calculate_length(y1);
    let len1 = calculate_length_withreference(&y1); // borrowing the string as a reference and not taking the ownership.
    println!("Length of the string is {len1}");

    /*
     * Dangling References
     * Languages that have pointers its possible to create a dangling pointer error.
     * With Rust that is not possible as the compiler gaurentees that the reference will always be valid.
     * Simple dangline reference means a reference that is not pointing to a valid memory location.
     * Dangling in other words is holding a reference to a value in a dead memory.
     * Basically in below example the function cannot pass reference value because as soon as the value is returned the heap is cleared and caller gets a dead memory reference which is what we call as dangling.
     * Here in rust this is checked at complier level and does not let us fail like in other languages where you can accidently create the dangling and crash the application.
     */
    // let reference_nothing = dangling_reference(); // dangling example
    let reference_nothing = no_dangling();
    println!("Dangling: {reference_nothing}");

    /*
     * Slice Type 
     * The below example is showes the motivation behind why we need slice.
     * So first_word function borrows the string and finds the space and returns the index. If no space then it returns the entire length.
     * But now see below we created sl_ex1 which has a data in the heap with hello world text.
     * We then take the length in the first word but we then clear the value of sl_ex1 but the word says 5 still and not in sync with the actual reference we wanted. A logic bug and can be error prone.
     * This is where we have slice.
     */
    // example 1
    let sl_ex1: String = String::from("hello world");
    let word = first_word(&sl_ex1);
    // sl_ex1.clear(); // this will throw error with example 2
    println!("{word}");
    // exampel 2
    let sl_ex2: String = String::from("Rohit Dubey");
    let rohit = &sl_ex2[0..5];
    let dubey = &sl_ex2[6..11];
    println!("{rohit}-{dubey}");

    // Other slices
    // Like string slice we have other slices too eg array of numbers
    let a = [1,2,3,4,5];
    let sliced_array = &a[1..3];
    // assert_eq!(sliced_array, &[2,4]); // this checks if two values are equal


}

// fn dangling_reference() -> &String {
//     let s = String::from("Hello");
//     &s
// }

fn no_dangling() -> String {
    let s = String::from("Hello");
    s
}

fn first_word(s: &str) -> &str {
    // Example 1
    // let bytes = s.as_bytes();
    // for (i, &item) in bytes.iter().enumerate() {
    //     if item == b' ' {
    //         return i;
    //     }
    // }

    // s.len()

    // Example 2 with String slice
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i]
        }
    }
    &s[..] 
    // .. means start at 0 index and end at the last index
    // In string slice if you want to start at 0 index you can just use ..5 which is equal to 0..5
    // similarly 5.. means start at 5 index and end at the last index which is equal to 5..len(s) which is equal to 5..s.len()



}


fn calculate_length(some_string: String) -> (String, usize) {
    let length = some_string.len();
    (some_string, length)
}

fn calculate_length_withreference(some_string: &String) -> usize {
    // some_string.push_str("string"); // This will throw an error because we are borrowing the string as a reference and we are not allowed to modify it.
    some_string.len()
}

fn change_and_give_ownership(some_string: String) -> String {
    let mut a = some_string;
    a.push_str(" World");
    return a;
}


fn takes_ownershiop(some_string: String) {
    println!("Some string ownership was taken by this function {some_string}");
}

fn makes_copy(some_integer: u32) {
    println!("Copy was made in this function {some_integer}")
}
