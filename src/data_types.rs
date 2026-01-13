// UWAGA
// wszystkie ID to po prostu u32

// STUDENT
// id: StudentId (u32)
// name: String
// semester: u8
// groups: Vec<GroupId> (Vec<u32>)
// grades: Vec<GradeId> (Vec<u32>)

// GROUP
// id: GroupId (u32)
// course_id: CourseId (u32)
// students: Vec<StudentId> (Vec<u32>)
use std::fmt::Display;
use std::fs;

pub type StudentId = u32;
pub type GroupId = u32;
pub type GradeId = u32;
pub type CourseId = u32;

pub struct Course {
    pub id: CourseId,
    pub name: String,
    pub groups: Vec<GroupId>,
}

pub struct Grade {
    pub id: GradeId,
    pub student: StudentId,
    pub course: CourseId,
    pub value: f32,
    pub date: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct Student {
    pub id: StudentId,
    pub name: String,
    pub semester: u8,
    pub groups: Vec<GroupId>,
    pub grades: Vec<GradeId>,
}
impl Display for Student {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct SchoolRegistry {
    pub students: Vec<Student>,
}

impl SchoolRegistry {
    pub fn new() -> Self {
        Self {
            students: Vec::new(),
        }
    }

    pub fn add_student(&mut self, value: Student) {
        self.students.push(value);
    }
}

pub fn save_registry(value: &SchoolRegistry) {
    use serde_json::to_string_pretty;

    let add_new: String = to_string_pretty(value).unwrap();
    fs::write("registry.json", add_new).unwrap();
}

pub fn load_registry() -> SchoolRegistry {
    let data: String = fs::read_to_string("registry.json").unwrap();
    serde_json::from_str(data.as_str()).unwrap()
}

pub struct Group {
    pub course: Course,
    pub students: Vec<Student>,
}

pub struct StudentIdFactory {
    pub next_id: StudentId,
}
impl StudentIdFactory {
    pub fn init() -> Self {
        Self { next_id: 0 }
    }

    pub fn next_id(&mut self) -> StudentId {
        self.next_id += 1;
        self.next_id
    }
}
