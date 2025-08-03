use std::io; //import the io module

fn main() {
    let options = ["apple", "banana", "mango"];

    let random_fruit: String = options[0].to_string();
    println!("{}", random_fruit);

    loop {
        println!("Guess a fruit!!");
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        println!("your answer is :{}", input);
        if random_fruit == input.trim() {
            println!("fruit was = {}", random_fruit);
            println!("your answer is = {} congratulation !!!", input);

            break;
        }
    }
}
