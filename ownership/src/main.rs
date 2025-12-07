fn main() {
    // stored on the stack
    /* let time = 2025;
    let year = time;
    println!("The time is {time}. It is the year {year}");
    let food = "pasta";

    // stored on the heap
    let text: String = String::new();
    let pop: String = String::from("Pepsi"); */

    /* let mut name = String::from("Kevin");
    println!("{name}");

    name.push_str(" Lapointe");
    println!("{name}");

    name.push_str("Jason"); */

    /* let person = String::from("Kevin");
    let genius = person.clone();
    println!("This is {person}" )*/

    // println!("My name is {person}");

    // let genius = person;

    // println!("My name is {person}");

    // rust calls for every varialbe in heap when the variable scope ends
    // drop(person);
    //

    // let my_stack_value = 2;
    // // memory address of my_stack_value
    // let my_int_reference = &my_stack_value;
    // // dereference (need a reference)
    // println!("{}", my_int_reference);

    // let my_heap_value = String::from("Toyota");
    // // memory address of my_heap_value
    // let my_heap_reference = &my_heap_value;
    // // dereference - interpolate a reference, references implement the display trait
    // println!("{}", my_heap_reference);

    // let ice_cream = "Cookies and Cream";
    // println!("{}", ice_cream)
    // let oranges = String::from("Oranges");
    // print_my_value(oranges);
    // println!("Your value is {oranges}");
    // let burger = String::from("Burger");
    // add_fries(burger);
    /*     let cake = bake_cake();
    println!("I now have a {cake} cake") */
    // let mut current_meal = String::new();
    // add_flour(current_meal);
    // add_sugar();

    let is_concert = true;
    let is_event = is_concert;
    println!("{is_concert}");
    println!("{is_event}");

    let sushi = String::from("Salmon");
    let dinner = sushi;
    // println!("{sushi} {dinner}");
    eat_meal(dinner);
}

fn eat_meal(mut meal: String) -> String {
    meal.clear();
    meal
}

// fn add_flour(mut meal: String) {
//     meal.push_str("Add flour");
//     meal
// }

// fn add_sugar() {}

// fn print_my_value(value: String) {
//     println!("Your value is {value}");
// }

// fn add_fries(mut meal: String) {
//     meal.push_str(" and Fries");
//     println!("{meal}");
// }

// fn bake_cake() -> String {
//     String::from("Chocolate Mousse")
// }
