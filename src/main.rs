// exercixe 1 - learning how ownership works
// fn main() {
//     let s1 = get_string();
//     println!("{}", s1);

//     let s2: String = String::from("kshitiz");
//     let s3: String = send_get_string(s2);

//     println!("{}", s3)
// }

// fn get_string() -> String {
//     let str: String = String::from("hello");
//     return str;
// }

// fn send_get_string(received_string: String) -> String {
//     return received_string;
// }

//---------------------------------------------------------------------

// exercise-2 returing the true ownership

//-----------------------***************************----------------------------------------------

// Method 1 -by returning the same paramater
// fn main() {
//     let str = String::from("population");
//     let (s2, str_length) = count_len(str);

//     println!("The length of {}  is {}", s2, str_length)
// }

// fn count_len(str: String) -> (String, usize) {
//     let length: usize = str.len() + 2;

//     return (str, length); // returning the ownership and lenght of the string
// }

//-----------------------***************************_--------------------------------------------------

// Method 2 -by using clone()- which creats the new clone of a varibale which ownership is to be transferred

// fn main() {
//     let str: String = String::from("population");
//     let str_length: usize = count_len(str.clone()); // used clone here to create a new variable which transfer the ownership

//     println!("The length of {}  is {}", str, str_length);
// }

// fn count_len(s: String) -> usize {
//     let length: usize = s.len();

//     return length; // returning the leght value
// }

//-----------------------***************************_--------------------------------------------------

// Method 3 - Because using tupel and clone()  is expensive task it consumes more memory
// In method 3 we will be using 'borrowing using &'
// fn main() {
//     let str: String = String::from("rusty");
//     let str_length: usize = count_len(&str); // passing the reference not the actual string
//     println!("The length of {}  is {}", str, str_length);
// }

// fn count_len(s: &String) -> usize {
//     let length: usize = s.len();

// return length;

fn main() {
    print!("run : cargo run --bin gussing-game")
}
