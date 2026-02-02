// materialize the module as private
mod greeter;

// import both the implementing type and the trait
// note: no reference to a::t is needed, since T is pub used in a.rs
use greeter::{Greeter, Greeting};

fn main() {
    println!("Hello, world!");
    let a = Greeter::create(None); // call the associated factory method
    let b  = Greeter::create(Some(String::from("Ola")));

    a.greet(); // call the implementing instance
    b.greet();
}
