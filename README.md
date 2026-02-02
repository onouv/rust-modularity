# Rust Modularity

## Get Started
```
cargo run
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.03s
     Running `target/debug/rust-modularity`
Hello, world!
Hoi from a Greeter!
Ola from a Greeter!

```

## Description

Personal preference for how to organize modules and submodules and the visibility of module contents (small to medium sized crates).

1) a module (`mod`) of name `greeter` has a file `greeter.rs` and *parallel* to its location a folder `greeter`, only if it contains further submodules. This is the newer convention in Rust

2) for a sub module, the same rules apply inside the parents folder. So, in the example module `greeting` is located like so: 
```
.../
    greeter.rs
    greeter/
        greeting.rs
```

3) As a default, a module does NOT expose its sub modules, but rather re-exports dedicated public items. The resulting API should be lean and straightforward. Therefore, al lot of stuff is usually hidden as private in the module and sub modules:

```[rust]
// greeter.rs

// private sub module
mod greeting;   

// re-export only dedicated items from sub module
pub use greeting::Greeting;  

pub struct Greeter {
    ...
}
```
Therefore, submodules of a module can be used opaquely like so 
```
//main.rs

use greeting::{ 
    Greeter, // direct export
    Greeting // re-export
};

...
```
4) a module should be named after the main domain type it exports. As a default these definitions should be made in the modules *.rs file

This setup is visualized here: !["pseudo UML" diagram](https://www.plantuml.com/plantuml/proxy?cache=no&src=https://raw.githubusercontent.com/onouv/rust-modularity/main/domain-model.puml)

The beige items represent rust modules. Light blue elements represent actual rust code objects. `rust modularity` is a binary crate holding a `main()` function and a `greeter` module, which is both privately materialized by a `mod` instruction and then imported via `use`. `greeter` is home to the `Greeter` struct which implements the `Greeting` trait. For this, `greeter` privately materializes `greeting` via `mod` and also re-exports it via `pub use`.