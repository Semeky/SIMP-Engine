pub struct Engine {
    pub name: String,
    pub version: String,
    pub is_running: bool,
}

impl Engine {
    pub fn new() -> Self {
        Self {
            name: String::from("SIMP Engine"),
            version: String::from("0.1.0"),
            is_running: false,
        }
    }

    pub fn initialize(&mut self) {
        println!("Initializing {}...", self.name);
        println!("Engine version: {}", self.version);

        self.is_running = true;

        println!("Engine initialized successfully!");
    }

    pub fn shutdown(&mut self) {
        println!("Shutting down {}...", self.name);

        self.is_running = false;

        println!("Engine stopped.");
    }
}