mod input;

use crate::data_types::*;
pub use input::InputHandler;

pub fn navigation(input_handler: &mut InputHandler) -> u8 {
    println!("What do you want to do?");
    println!("1 - add student");
    println!("2 - remove students");
    println!("3 - check the list of students");
    println!("4 - exit");

    input_handler.read_number() as u8
}

pub fn add_students(input_handler: &mut InputHandler, registry: &mut Registry) {
    {
        println!("How many students do you want to add?");

        let students_number = input_handler.read_number();

        for _ in 0..students_number {
            registry.add_student(get_student_data(input_handler));
        }
    }
}

pub fn remove_students(input_handler: &mut InputHandler, registry: &mut Registry) {
    println!("You chose 2.");

    // FIXME: highly inefficient, because we're cloning the students hashmap just to get id's and names.
    // if there is a lot, say 10_000 students, it's a bit memory and time expensive
    // not that much, because 10_000 students still weight less than 100MB, so for a modern PC it's not a problem
    // but why use a modern PC for this if it could run in container or on raspberry pi?
    // -- suap
    for (id, student) in registry.students.clone() {
        println!("Do you want to remove {}?", student);
        println!("y - yes, n - no");

        let answer = input_handler.read_string();
        // the "answer" above still lives, but we hide it's name by the name of variable below
        let answer = answer.as_str();

        match answer {
            "y" => {
                registry.students.remove(&id);
                println!("Removing student: {}", student)
            }
            "n" => {
                println!("Not removing this student.");
            }
            _ => println!("Incorrect choice."),
        }
    }
}

pub fn list_students(registry: &Registry) {
    // FIXME: highly inefficient, because we're cloning the students hashmap just to get their names.
    // if there is a lot, say 10_000 students, it's a bit memory and time expensive
    // not that much, because 10_000 students still weight less than 100MB, so for a modern PC it's not a problem
    // but why use a modern PC for this if it could run in container or on raspberry pi?
    // -- suap
    for (_, student) in registry.students.clone() {
        println!("{}", student);
    }
}

pub fn get_student_data(input_handler: &mut InputHandler) -> String {
    println!("Enter student's name:");
    input_handler.read_string()
}
