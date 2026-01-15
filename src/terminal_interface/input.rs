use std::io::stdin;

pub struct InputHandler {
    stdin_handle: std::io::Stdin,
    buffer: String,
}
impl InputHandler {
    pub fn new() -> Self {
        Self {
            stdin_handle: stdin(),
            buffer: String::new(),
        }
    }

    pub fn read_string(&mut self) -> String {
        self.buffer.clear();
        self.stdin_handle.read_line(&mut self.buffer).unwrap();
        self.buffer.trim().to_string()
    }

    pub fn read_number(&mut self) -> i128 {
        self.buffer.clear();
        self.stdin_handle.read_line(&mut self.buffer).unwrap();
        self.buffer.trim().parse().unwrap()
    }
}
