#[path = "games/mod.rs"]
mod games;
use exact_game_core::*;
fn lists<G: Game>(game: u32) {
    let r = G::registration();
    println!("game {game} {} {}", r.tick_rate(), r.lists().len());
    for l in r.lists() {
        println!(
            "{} {} {} {} {} {}",
            l.name,
            l.id.0,
            l.columns.len(),
            l.looks.len(),
            l.resources.len(),
            l.cues.len()
        );
    }
}
fn main() {
    lists::<games::Counted>(0);
    lists::<games::Opened>(1);
    lists::<games::Leaky>(2);
    lists::<games::Narrow>(3);
    lists::<games::Bell>(4);
    lists::<games::first::Ship>(5);
    lists::<games::second::Ship>(6);
    lists::<games::strict::Ship>(7);
    lists::<games::other::Ship>(8);
    lists::<games::slow::Tuned>(9);
    lists::<games::fast::Tuned>(10);
    lists::<games::Orbit>(11);
}
