// Inspect a real expansion of components!, including the listed marker.
use exact_game_core::{Class, Component, Listed};
use exact_game_render_core::{list, Place};

fn main() {
    let _: Listed = Place::LISTED;
    let schema = list();
    assert_eq!(Place::LIST.0, schema.id.0);
    assert!(matches!(Place::CLASS, Class::Look));
    assert_eq!(Place::ID, schema.looks[Place::INDEX as usize].id);
    assert!(schema.columns.is_empty());
    println!(
        "list: {:#018x}, id: {:#018x}, index: {}, class: {}",
        Place::LIST.0, Place::ID, Place::INDEX, Place::CLASS as u32
    );
}
