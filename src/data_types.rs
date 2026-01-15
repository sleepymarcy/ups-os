use std::collections::HashMap;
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
impl Student {
    fn new(id: StudentId, name: &str) -> Self {
        Self {
            id,
            name: name.to_string(),
            semester: 0,
            groups: Vec::new(),
            grades: Vec::new(),
        }
    }
}
impl Display for Student {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}]: {}", self.id, self.name)
    }
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Registry {
    last_student_id: StudentId,
    pub students: HashMap<StudentId, Student>,
}

impl Registry {
    pub fn new() -> Self {
        Self {
            last_student_id: 0,
            students: HashMap::new(),
        }
    }

    pub fn add_student(&mut self, name: &str) {
        self.last_student_id += 1;
        self.students.insert(
            self.last_student_id,
            Student::new(self.last_student_id, name),
        );
    }

    pub fn students_sorted(&self) -> Vec<String> {
        let mut names: Vec<_> = Vec::with_capacity(self.students.len());

        let mut keys: Vec<_> = self.students.keys().collect();
        keys.sort();
        for key in keys {
            names.push(format!("{}", self.students.get(key).unwrap()));
        }
        names
    }
}

pub fn save_registry(value: &Registry) {
    let add_new: String = serde_json::to_string_pretty(value).unwrap();
    fs::write("registry.json", add_new).unwrap();
}

pub fn load_registry() -> Registry {
    const REGISTRY_FILE: &str = "registry.json";
    let maybe_data = fs::read_to_string(REGISTRY_FILE);
    // TODO: let the user chose if they want to create a new registry.
    // reasoning: there may be some corruption in REGISTRY_FILE that prevents it to be loaded,
    // but we may still want to recover the data. what if we have 10_000 valid students there?
    // if we create new file we'll lose all of their data. that would be an f.ing disaster.
    // FIXME: also, this doesn't read well for a fellow programmer
    match maybe_data {
        Ok(data) => {
            let problem = serde_json::from_str(data.as_str());
            match problem {
                Ok(data) => data,
                Err(_) => Registry::new(),
            }
        }
        Err(_) => Registry::new(),
    }
}

// GROUP
// id: GroupId (u32)
// course_id: CourseId (u32)
// students: Vec<StudentId> (Vec<u32>)
pub struct Group {
    pub course: Course,
    pub students: Vec<Student>,
}
