use godot::{classes::GdextTwoClass, prelude::*};

#[derive(GodotClass)]
#[class(base = Node2D, init)]
struct GdextOneClass {
    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for GdextOneClass {
    fn ready(&mut self) {
        let mut gdext_two = GdextTwoClass::new_alloc();
        let foo = gdext_two.foo();
        let bar = gdext_two.bar();

        godot_print!("gdext_two: {foo}, {bar}");
    }
}

struct MyExtension;

#[gdextension]
unsafe impl ExtensionLibrary for MyExtension {}
