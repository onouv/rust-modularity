// reexport the type imported from our submodule,
// so it can be used there as a::T rather than a::t::T
pub use greeting::Greeting;

// privately materialize our submodule, so it only gets introduced
// only once into the compiled code
mod greeting;

pub struct Greeter {
    greeting: String,
}

impl Greeter {
    pub fn create(greeting: Option<String>) -> impl Greeting {
        if let Some(g) = greeting {
            return Self { greeting: g };
        } 
        
        Self {
            greeting: String::from("Hoi"),
        }
    }
}
impl Greeting for Greeter {
    fn greet(&self) {
        println!("{} from a Greeter!", self.greeting);
    }
}
