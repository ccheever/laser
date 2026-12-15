// Try to expose the fields needed by the K renderer, without imitating
// the provider's ABI or turning a Rust reference into a numeric address.
use exact_game_render_core::{Changes, ClipId, Pass, PayloadId, Records, Registrar, Reported};
use exact_game_asset::Shelf;
fn project(p: PayloadId, c: ClipId, w: &Records<'_>, r: &Registrar<'_>, a: &Changes<'_>,
           v: &Reported<'_>, d: &Pass<'_>, s: &Shelf) {
    let _ = p.generation;
    let _ = c.renderer;
    let _ = &w.waiting;
    let _ = &r.registered;
    let _ = &a.rows;
    let _ = &v.store;
    let _ = &d.collected;
    let _ = &s.0;
}
