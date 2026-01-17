#![allow(warnings)]

mod data_types;
mod terminal_interface;

use std::ops::Add;

use iced::{
    self, Element,
    wgpu::wgc::registry,
    widget::{button, column, text, text_input},
};

use crate::{
    data_types::{Registry, Student, load_registry, save_registry},
    terminal_interface::list_students,
};

fn main() -> iced::Result {
    // terminal_interface::run();
    iced::run(update_state, view)
}

// #[derive(Default)]
struct App {
    // data for UI
    student_name: String,
    students_list: String,

    // internal data base
    registry: Registry,
}
impl Default for App {
    fn default() -> Self {
        Self {
            student_name: String::default(),
            students_list: String::new(),
            registry: Registry::new(),
        }
    }
}

#[derive(Clone)]
enum UiMessage {
    ThingHappened(String),
    AddStudentPressed,
}

// update view and send message to update_state
fn view(state: &App) -> Element<UiMessage> {
    // name: text input
    column![
        text_input("Student's name", &state.student_name).on_input(UiMessage::ThingHappened),
        button("Add student").on_press(UiMessage::AddStudentPressed),
        text(&state.students_list),
    ]
    .into()
    // add student: button
}

fn update_state(state: &mut App, message: UiMessage) {
    match message {
        UiMessage::ThingHappened(text) => state.student_name = text,
        UiMessage::AddStudentPressed => {
            state.registry.add_student(&state.student_name);
            // terminal_interface::list_students(&state.registry);
            state.student_name.clear();
            state.students_list.clear();

            for student in state.registry.students_sorted() {
                state.students_list.push_str(&format!("{}", student));
                state.students_list.push('\n');
            }
        }
    }
}

// ICED works like this:
// 1) you specify what data is used in the app -> state: struct
//    - state has to implement Default
// 2) you specify how the app looks -> view: function
//    - has to have 1 argument that is a refference (to your state)
// 3) you specify what "events" will happen and a way to communicate them -> message: enum
//    - has to derive clone
// 4) you specify what the app should do with the "event" (messages) -> update: function
//    - has to have 2 arguments: mutable reference to state, and a message
// 5) you run the app giving the function pointers to it -> run(update, view)
