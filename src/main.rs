use std::io;

//Define our menu here!
//all in lowercase
const MEAT: [&str; 10] = [
    "ham",
    "turkey",
    "cappacuolo",
    "steak",
    "chicken",
    "salami",
    "pepperoni",
    "prosciuttini",
    "roast beef",
    "bacon",
];
const CHEESE: [&str; 3] = ["american", "provolone", "swiss"];
const ADDITIONS: [&str; 14] = [
    "lettuce",
    "tomato",
    "blue cheese dressing",
    "ranch",
    "yellow mustard",
    "brown mustard",
    "honey mustard",
    "mayo",
    "frank's",
    "cpr",
    "jalapenos",
    "banana peppers",
    "pickles",
    "chipotle mayo",
]; //Things on the front line mostly

fn main() {
    quiz_start();
}

fn quiz_start() {
    fn print_help() {
        println!(
            "We have multiple modes, like being given the number and you supply the name and ingredients"
        );
        println!(
            "There is also the option to be given the name and you give the number and ingredients"
        );
        println!("and finally the last mode, given ingredients and you supply number and name!");
        println!(
            "Enter 1, 2, or 3 for each mode in order(1=you get number, 2=u get name, 3 you get ingredients)"
        );
    }

    println!("Welcome to the Jersey Mike's menu test!\n I hope you enjoy this friendly quiz!");
    print_help();

    //Get user input
    let mut user_input: String = String::new();
    io::stdin()
        .read_line(&mut user_input) //reads the input entered in the console
        .expect("Failed to read line!");

    process_input(user_input);
}

//We use nested functions here to order our logic and keep things tidy, there are 3 different quizes that are each different functions
//Albeit some logic could be optimized but this words for now
fn process_input(user_input: String) {
    let user_int = match user_input.trim().parse::<i32>() {
        //do not forget String.trim()
        Ok(number) => number,
        Err(e) => {
            println!("Failed to parse integer: {}, input: {}", e, user_input);
            return; // Exit the function or handle the error as appropriate
        }
    };

    fn quiz_given_name() {}

    fn quiz_given_num() {}

    fn quiz_given_ingredients() {}

    match user_int {
        1 => quiz_given_name(),
        2 => quiz_given_num(),
        3 => quiz_given_ingredients(),
        _ => panic!("Screw you, panic"),
    }
}
