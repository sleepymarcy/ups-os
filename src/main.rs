// #![allow(warnings)]

mod data_types;

use data_types::*;

use std::io::stdin;

struct InputHandler {
    stdin_handle: std::io::Stdin,
    buffer: String,
}
impl InputHandler {
    fn new() -> Self {
        Self {
            stdin_handle: stdin(),
            buffer: String::new(),
        }
    }

    fn read_string(&mut self) -> String {
        self.buffer.clear();
        self.stdin_handle.read_line(&mut self.buffer).unwrap();
        self.buffer.trim().to_string()
    }

    fn read_number(&mut self) -> i128 {
        self.buffer.clear();
        self.stdin_handle.read_line(&mut self.buffer).unwrap();
        self.buffer.trim().parse().unwrap()
    }
}

fn main() {
    let mut registry = load_registry();
    let mut input_handler = InputHandler::new();

    match navigation(&mut input_handler) {
        1 => add_students(&mut input_handler, &mut registry),
        2 => delete_students(&mut input_handler, &mut registry),
        3 => list_students(&registry),
        4 => std::process::exit(0),
        _ => println!("Nieprawidłowy wybór."),
    }

    save_registry(&registry);
}

fn navigation(input_handler: &mut InputHandler) -> u8 {
    println!("Co chcesz zrobić?");
    println!("1 - dodać studenta");
    println!("2 - usunąć studenta");
    println!("3 - sprawdzić listę studentów");
    println!("4 - wyjść");

    input_handler.read_number() as u8
}

fn add_students(input_handler: &mut InputHandler, registry: &mut SchoolRegistry) {
    {
        println!("Ilu studentów chcesz dodać?");

        let students_number = input_handler.read_number();

        for _ in 0..students_number {
            registry.add_student(get_student_data(input_handler));
        }
    }
}

fn delete_students(input_handler: &mut InputHandler, registry: &mut SchoolRegistry) {
    println!("Wybrałeś 2.");
    // let mut index: usize = 0;
    // let mut deleting = false;

    let mut students_to_delete: Vec<usize> = Vec::new();

    for i in 0..registry.students.len() {
        println!("Czy chcesz usunąć studenta {}?", registry.students[i]);
        println!("y - tak, n - nie");

        let answer = input_handler.read_string();
        // the "answer" above still lives, but we hide it's name by the name of variable below
        let answer = answer.as_str();

        match answer {
            "y" => {
                // deleting = true;
                // index = i;
                students_to_delete.push(i);
                println!("Zaznaczam studenta spod indeksu {} do usunięcia.", i)
            }
            "n" => {
                println!("Nie usuwam");
            }
            _ => println!("Nieprawidłowy wybór."),
        }
    }
    // sprawdz, czy index jest poprawny
    // if deleting == true {

    // reversing the vector so that we don't go out of bounds
    // while deleting, because "Vec::remove(i)" shifts stuff to the left
    students_to_delete.reverse();
    for index in students_to_delete {
        println!();
        println!("Usuwam studenta pod indeksem: {:?}", index);
        registry.students.remove(index);
    }
}

fn list_students(registry: &SchoolRegistry) {
    for student in registry.students.clone() {
        println!("{}", student);
    }
}

fn get_student_data(input_handler: &mut InputHandler) -> Student {
    println!("Wpisz poniższe dane aby stworzyć kartę studenta.");
    let temp_id = 0;

    println!("imie: ");

    let name = input_handler.read_string();

    println!("numer semestru: ");

    let semester: u8 = input_handler.read_number() as u8;

    Student {
        id: temp_id,
        name,
        semester,
        groups: Vec::new(),
        grades: Vec::new(),
    }
}
