#![allow(warnings)]

mod data_types;
mod terminal_interface;

use std::ops::Add;

use iced::{
    self, Element,
    wgpu::wgc::registry,
    widget::{button, column, row, text, text_input},
};

use crate::{
    data_types::{Registry, Student, StudentId, load_registry, save_registry},
    terminal_interface::list_students,
};

fn main() -> iced::Result {
    // terminal_interface::run();
    iced::run(update_state, view)
}

// #[derive(Default)]
struct AppState {
    // data for UI
    student_name: String,
    student_list: Vec<(StudentId, String)>,

    // internal data base
    registry: Registry,
}
impl AppState {
    fn reload_students_list(&mut self) {
        let students = self.registry.students_sorted();
        self.student_list.clear();
        for student in students {
            self.student_list.push((student.id, format!("{}", student)));
        }
    }
}
impl Default for AppState {
    fn default() -> Self {
        Self {
            student_name: String::default(),
            student_list: Vec::new(),
            registry: Registry::new(),
        }
    }
}

#[derive(Clone)]
enum UiMessage {
    ThingHappened(String),
    AddStudentPressed,
    RemoveStudentPressed(StudentId),
}

fn view(state: &AppState) -> Element<UiMessage> {
    let mut dzieci = Vec::new();

    for (id, student_formatted) in &state.student_list {
        let dane_studenta = format!("{}", student_formatted);
        dzieci.push(
            row![
                text(dane_studenta),
                button("Remove").on_press(UiMessage::RemoveStudentPressed(*id))
            ]
            .into(),
        );
    }

    let widget_kolumna_ze_studentami = column(dzieci);

    column![
        text_input("Student's name", &state.student_name).on_input(UiMessage::ThingHappened),
        button("Add student").on_press(UiMessage::AddStudentPressed),
        widget_kolumna_ze_studentami,
    ]
    .into()
}

fn update_state(state: &mut AppState, message: UiMessage) {
    match message {
        UiMessage::ThingHappened(text) => state.student_name = text,
        UiMessage::AddStudentPressed => {
            state.registry.add_student(&state.student_name);
            state.student_name.clear();
            state.reload_students_list();
        }
        UiMessage::RemoveStudentPressed(id) => {
            state.registry.students.remove(&id);
            state.reload_students_list();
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
