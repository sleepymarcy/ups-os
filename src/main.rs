// #![allow(warnings)]

mod data_types;
mod terminal_interface;

use data_types::*;
use terminal_interface::{InputHandler, add_students, list_students, navigation, remove_students};

fn main() {
    let mut registry = load_registry();
    let mut input_handler = InputHandler::new();

    match navigation(&mut input_handler) {
        1 => add_students(&mut input_handler, &mut registry),
        2 => remove_students(&mut input_handler, &mut registry),
        3 => list_students(&registry),
        4 => (),
        _ => println!("Incorrect choice."),
    }
    save_registry(&registry);
}
