use exact_game_core::*;
use exact_game_web::{k, Renderer, WebGame};
include!("constants.rs");

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Data)]
pub struct Sprite {
    pub x: u8,
    pub cell: u8,
    pub score: u8,
}
impl Sprite {
    pub fn bits(self) -> u32 {
        k::gw_sprite(self.x, self.cell, self.score).unwrap()
    }
    fn unpack(bits: u32) -> Self {
        let [x, cell, score, _] = bits.to_le_bytes();
        Self { x, cell, score }
    }
}
components! { resources: [Sprite] }
pub struct Walk;
impl Game for Walk {
    type Args = ();
    fn registration() -> Registration {
        let mut r = Registration::new();
        for step in 0.. {
            r = match k::gw_register(step).unwrap() {
                0 => return r,
                1 => r.hz(k::gw_canvas(1).unwrap() as u32),
                2 => r.list(list()),
                3 => r.list(publish::list()),
                _ => unreachable!(),
            };
        }
        unreachable!()
    }
    fn setup(world: &mut World, _: &()) {
        match k::gw_world(0, false, false).unwrap() {
            1 => {
                world.insert_resource(Sprite::unpack(k::gw_initial().unwrap()));
            }
            _ => unreachable!(),
        }
    }
    fn tick(world: &mut World, input: &Input, _: &()) {
        let player = input.player(Player(k::gw_canvas(3).unwrap() as u8));
        let (left, right) = (player.pressed(ACTIONS[0]), player.pressed(ACTIONS[1]));
        match k::gw_world(1, left, right).unwrap() {
            0 => (),
            2 => {
                let mut sprite = world.resource_mut::<Sprite>();
                let bits = sprite.bits();
                let update = k::gw_walk(bits, left, right).unwrap();
                if bits != update {
                    *sprite = Sprite::unpack(update);
                }
            }
            _ => unreachable!(),
        }
    }
    fn present(world: &Read, present: &mut Present, _: &Settings) {
        match k::gw_world(2, false, false).unwrap() {
            3 => present.global(|out| {
                let sprite = *out.resource::<Sprite>(world);
                out.look(Publish::new(SPRITE, &sprite));
            }),
            _ => unreachable!(),
        }
    }
}
impl WebGame for Walk {
    fn identity() -> Identity {
        Identity {
            logic: k::gw_canvas(2).unwrap(),
            content: k::gw_world(4, false, false).unwrap().into(),
        }
    }
    fn producers(_: &mut Renderer) {
        assert_eq!(k::gw_world(3, false, false).unwrap(), 0);
    }
}
