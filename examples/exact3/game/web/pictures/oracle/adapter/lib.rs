pub use exact_game_asset::Shelf;
use exact_game_web::{Renderer, Session, WebGame};
pub trait Pictured: WebGame {
    fn pictures(renderer: &mut Renderer, shelf: &Shelf);
}
pub fn shelve<G: Pictured>(s: &mut Session) -> u32 {
    drive(s, 1, 0, Some(G::pictures))
}
pub fn record(s: &mut Session, digest: u64) -> u32 {
    drive(s, 2, digest, None)
}
pub fn absent(s: &mut Session) -> u32 {
    drive(s, 3, 0, None)
}
pub fn upload(s: &mut Session) -> u32 {
    drive(s, 4, 0, None)
}
#[cfg(debug_assertions)]
pub fn bound(s: &mut Session, bytes: u32) -> u32 {
    drive(s, 5, bytes.into(), None)
}

fn drive(s: &mut Session, op: u32, arg: u64, add: Option<fn(&mut Renderer, &Shelf)>) -> u32 {
    let mut cmd = k::wp_start(op).unwrap();
    let mut bytes = None;
    let mut wanted = None;
    let mut frame = None;
    let mut result = Ok(());
    while cmd != 0 {
        result = match cmd {
            10 | 11 => {
                bytes = Some(std::mem::take(&mut s.bytes));
                Ok(())
            }
            1 => {
                let shared = s.shared();
                #[cfg(debug_assertions)]
                match k::wp_seed(
                    cfg!(web_seed_digest_unchecked),
                    cfg!(web_seed_rebuild_gate_open),
                )
                .unwrap()
                {
                    1 => shared.seed = Some(exact_game_web::Seed::DigestUnchecked),
                    2 => shared.seed = Some(exact_game_web::Seed::RebuildLeavesGateOpen),
                    _ => {}
                }
                shared.shelve(bytes.take().unwrap(), add.unwrap(), exact_game_2d::arrive)
            }
            2 => s.shared().record(arg, bytes.take().unwrap()),
            3 => s.shared().healthy(),
            4 => s.shared().upload().map(|value| frame = Some(value)),
            #[cfg(debug_assertions)]
            5 => s.shared().layer_bound(u32::try_from(arg).unwrap()),
            6 => s.shared().wanted().map(|value| wanted = Some(value)),
            7 => {
                let ids = wanted.take().unwrap();
                assert!(k::wp_fits(u64::try_from(ids.len()).unwrap()).unwrap(), "digest list exceeds K output capacity");
                let n = k::wp_size(ids.len().try_into().unwrap()).unwrap();
                s.output.resize(n.try_into().unwrap(), 0);
                assert!(k::wp_write(&ids, &mut s.output).unwrap());
                Ok(())
            }
            8 => Err(s.shared().absent()),
            9 => {
                s.encode(frame.take().unwrap(), k::wp_live().unwrap());
                Ok(())
            }
            _ => unreachable!(),
        };
        cmd = k::wp_next(cmd, result.is_ok()).unwrap();
    }
    s.done(result)
}
#[macro_export]
macro_rules! export {
    ($game:ty) => {
        exact_game_web::calls! {
            shelve(s) -> u32 = $crate::shelve::<$game>(s);
            record(s, digest: u64) -> u32 = $crate::record(s, digest);
            absent(s) -> u32 = $crate::absent(s);
            arrived(s) -> u32 = $crate::k::wp_arrived(s.shared().arrived()).unwrap();
            upload(s) -> u32 = $crate::upload(s);
            pictures_facts(_s) -> u64 = $crate::k::wp_facts(<exact_game_asset::Facts as exact_game_web::core::Component>::ID).unwrap();
        }
        #[cfg(debug_assertions)]
        exact_game_web::calls! {
            layer_bound(s, bytes: u32) -> u32 = $crate::bound(s, bytes);
        }
    };
}
