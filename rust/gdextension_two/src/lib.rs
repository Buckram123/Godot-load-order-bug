use godot::prelude::*;

#[derive(GodotClass)]
#[class(base = Node2D, init)]
struct GdextTwoClass {
    base: Base<Node2D>,
    counter: u32,
}

#[godot_api]
impl GdextTwoClass {
    #[func]
    fn foo(&self) -> u32 {
        godot_print!("foo");
        self.counter
    }

    #[func]
    fn bar(&mut self) -> u32 {
        self.counter += 1;
        godot_print!("bar:{}", self.counter);
        self.counter
    }
}

struct MyExtension;

#[gdextension]
unsafe impl ExtensionLibrary for MyExtension {}
