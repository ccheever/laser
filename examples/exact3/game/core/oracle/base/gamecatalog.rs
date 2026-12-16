#[path = "games/mod.rs"]
mod games;
use exact_game_core::{data::fnv1a, Game};
use std::any::type_name;

fn record<G: Game>() {
    let name = type_name::<G>();
    let key = fnv1a(name.as_bytes());
    eprintln!("{key}");
    let declaration = G::registration();
    let mut words = vec![
        key, fnv1a(type_name::<G::Args>().as_bytes()),
        u64::from(declaration.tick_rate()), declaration.lists().len() as u64,
    ];
    for operation in ["setup", "tick", "present", "view"] {
        words.push(fnv1a(format!("{name}::{operation}").as_bytes()));
    }
    for list in declaration.lists() {
        words.extend([list.id.0, list.columns.len() as u64, list.looks.len() as u64,
                      list.resources.len() as u64, list.cues.len() as u64]);
    }
    assert!(words.len() <= 33);
    words.resize(33, 0);
    for value in words { println!("{value}"); }
}

fn main() {
    record::<games::Counted>();
    record::<games::Opened>();
    record::<games::Leaky>();
    record::<games::Narrow>();
    record::<games::Bell>();
    record::<games::first::Ship>();
    record::<games::second::Ship>();
    record::<games::strict::Ship>();
    record::<games::other::Ship>();
    record::<games::slow::Tuned>();
    record::<games::fast::Tuned>();
    record::<games::Orbit>();
    record::<exact_game_drift::Drift>();
}
