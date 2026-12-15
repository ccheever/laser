mod game;
use exact_game_core::*;
use exact_game_web::{k, schema::Bridge, WebGame};
use game::{Sprite, Walk, ACTIONS, SEED, SPRITE};

fn replay() -> (Sprite, u64) {
    let (mut sim, mut sprite, mut hash) = (None, None, None);
    let mut tag = 0;
    let mut error = None;
    loop {
        let request = k::gw_demo(tag, error.is_none()).unwrap();
        tag = request & 255;
        let arg = request >> 8;
        match tag {
            0 => return (sprite.unwrap(), hash.unwrap()),
            1 => match Sim::new::<Walk>((), SEED, Walk::identity()) {
                Ok(s) => sim = Some(s),
                Err(e) => error = Some(format!("{e:?}")),
            },
            2 | 3 => {
                let s = sim.as_mut().unwrap();
                let action = ACTIONS[arg as usize].into();
                let kind = match tag {
                    2 => InputKind::Pressed(action),
                    _ => InputKind::Released(action),
                };
                let event = InputEvent {
                    at: s.tick(),
                    player: Player(k::gw_canvas(3).unwrap() as u8),
                    kind,
                };
                error = s.input(event).err().map(|e| format!("{e:?}"));
            }
            4 => {
                sim.as_mut().unwrap().step(arg.into());
            }
            5 => {
                sim.as_mut().unwrap().present(&Settings::default());
            }
            6 => {
                let mut bytes = [0; 32];
                let end = k::gw_label(2, &mut bytes).unwrap();
                let name = std::str::from_utf8(&bytes[..end as usize]).unwrap();
                let value = sim.as_ref().unwrap().looks().publication(name);
                match value.map(|p| data::decode(p.bytes())) {
                    Some(Ok(s)) => sprite = Some(s),
                    other => error = Some(format!("{other:?}")),
                }
            }
            7 => hash = Some(sim.as_ref().unwrap().hash()),
            _ => panic!("{error:?}"),
        }
    }
}

fn main() {
    let arg = std::env::args().nth(1).unwrap_or_default();
    match k::gw_mode(arg.as_bytes()).unwrap() {
        1 => {
            let (sprite, hash) = replay();
            let mut dst = [0; 128];
            let n = k::gw_replay(&mut dst, sprite.bits(), hash).unwrap();
            println!("{}", std::str::from_utf8(&dst[..n as usize]).unwrap());
        }
        2 => Bridge::new(ACTIONS).publication(SPRITE).print::<Walk>(SEED),
        _ => unreachable!(),
    }
}
