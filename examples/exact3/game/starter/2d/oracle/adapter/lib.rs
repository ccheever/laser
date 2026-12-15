use exact_game_2d::Shape;
use exact_game_core::math::{Pose, Vec2, Vec3};
use exact_game_core::*;
use exact_game_render_core::Place;
use exact_game_web::{Renderer, WebGame};

/// The game's identity, which a save carries and a load checks: change `logic` when
/// a change to the rules makes an older save mean something else.
pub const IDENTITY: Identity = Identity {
    logic: 0x1c41_4b03_d9df_379e,
    content: 0,
};

/// The seed the page, the window and the tests start a world from.
pub const SEED: u64 = 1;

/// What a host starts the game with.
#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub struct Args {
    /// No tick runs while this is set.
    pub paused: bool,
    /// How far one tick of an action sends the marker, in sixty-fourths of a unit.
    /// The default is one glide, so the marker arrives in the tick that sends it.
    pub stride: u8,
}

impl Default for Args {
    fn default() -> Self {
        Self {
            paused: k::st_paused().unwrap(),
            stride: u8::try_from(k::st_default().unwrap()).unwrap(),
        }
    }
}

/// The marker: where it is and where it is going, in sixty-fourths of a unit from
/// the centre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Data)]
pub struct Marker {
    pub at: i32,
    pub target: i32,
}

/// What the marker tells the host when it comes to rest, on the topic `arrived`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Data)]
pub struct Arrived {
    pub at: i32,
}

components! {
    saved: [Marker],
}

/// The farthest the marker goes from the centre.
pub const REACH: i32 = 160;

/// How far the marker moves toward its target in one tick.
pub const GLIDE: i32 = 4;

pub struct TheGame;
impl Game for TheGame {
    type Args = Args;
    fn registration() -> Registration {
        let mut reg = Registration::new()
            .hz(k::st_register().unwrap())
            .pause("paused");
        for i in 0.. {
            reg = match k::st_list(i).unwrap() {
                1 => reg.list(list()),
                2 => reg.list(exact_game_2d::list()),
                3 => reg.list(exact_game_render_core::list()),
                _ => break,
            };
        }
        reg
    }
    fn setup(w: &mut World, _: &Args) {
        let initial = k::st_setup().unwrap();
        w.spawn((
            Marker {
                at: initial,
                target: initial,
            },
            Transform(Pose::IDENTITY),
        ));
    }
    fn tick(w: &mut World, input: &Input, args: &Args) {
        let p = input.player(Player(0));
        let found = w.query::<&Marker>().iter().next().map(|(e, m)| (e, *m));
        let Some((e, m)) = found else { return };
        let mut row = [0; 3];
        let mut writes = k::st_tick(
            m.at,
            m.target,
            args.stride,
            p.held("left"),
            p.pressed("left"),
            p.held("right"),
            p.pressed("right"),
            &mut row,
        )
        .unwrap();
        if writes == 16 || writes == 32 {
            // Cargo profiles can enable overflow checks independently of
            // debug assertions. Raise K's requested Rust overflow in this
            // compilation unit. Only an unchecked profile reaches the retry.
            let one = std::hint::black_box(1i32);
            let _ = if writes == 16 {
                i32::MAX + one
            } else {
                i32::MIN - one
            };
            writes = k::st_tick_release(
                m.at,
                m.target,
                args.stride,
                p.held("left"),
                p.pressed("left"),
                p.held("right"),
                p.pressed("right"),
                &mut row,
            )
            .unwrap();
        }
        assert_ne!(writes, 8, "short marker output loan");
        let at = row[0] as i32;
        if writes & 1 != 0 {
            *w.require_mut::<Marker>(e) = Marker {
                at,
                target: row[1] as i32,
            };
        }
        if writes & 2 != 0 {
            w.require_mut::<Transform>(e).0.translation.x = f32::from_bits(row[2]);
        }
        if writes & 4 != 0 {
            w.emit("arrived", Arrived { at });
        }
    }
    fn view(read: &Read, v: &mut ViewTick) {
        let [w, h] = v.size_pixels();
        v.camera(Camera::new(
            Pose::IDENTITY,
            Lens::orthographic(k::st_camera(w, h).unwrap()),
        ));
        let mut r = [0; 12];
        for i in 0.. {
            if !k::st_view(w, h, i, &mut r).unwrap() {
                break;
            }
            let f = |j: usize| f32::from_bits(r[j]);
            let fill = r[1].to_le_bytes();
            let mut shape = match r[0] {
                1 => Shape::rounded_box(Vec2::new(f(5), f(6)), f(7), fill),
                2 => Shape::ring(f(5), f(6), fill),
                3 => Shape::capsule(Vec2::new(f(5), f(6)), f(7), fill),
                4 => Shape::circle(f(5), fill),
                _ => unreachable!(),
            }
            .layer(r[2] as i16);
            if r[4] != 0 {
                shape = shape.outline(f(4), r[3].to_le_bytes());
            }
            let place = Place(Pose {
                translation: Vec3::new(f(8), f(9), 0.),
                ..Pose::IDENTITY
            });
            match i {
                0 => {
                    v.instance("field").look(shape);
                }
                1 => {
                    v.instance("circle").look(shape);
                }
                2 => {
                    v.instance("centre").look(shape);
                }
                3 => {
                    v.instance("shadow").look(place).look(shape);
                }
                4 => {
                    v.instance("track").look(shape);
                }
                11 => read
                    .query::<&Marker>()
                    .for_each_entity(|e, _| v.look(e, shape.clone())),
                _ => {
                    let side = r[10] as i32;
                    match r[11] as i32 {
                        0 => {
                            v.instance(&side).look(place).look(shape);
                        }
                        arm => {
                            v.instance(&[side, arm]).look(place).look(shape);
                        }
                    }
                }
            }
        }
    }
}
impl WebGame for TheGame {
    fn identity() -> Identity {
        Identity {
            logic: k::st_identity(false).unwrap(),
            content: k::st_identity(true).unwrap(),
        }
    }
    fn producers(renderer: &mut Renderer) {
        let atlas = exact_game_2d::Atlas::flat(1, 1, &[k::st_producers().unwrap().to_le_bytes()]);
        renderer.add(exact_game_2d::Sprites::new(atlas).shapes());
    }
}
#[cfg(target_arch = "wasm32")]
exact_game_web::export!(TheGame);
#[cfg(not(target_arch = "wasm32"))]
pub fn bindings() -> exact_game_native::Bindings {
    let mut bindings = exact_game_native::Bindings::new();
    for i in 0.. {
        let code = k::st_binding(i).unwrap();
        if code == 0 {
            break;
        }
        let action = ["", "left", "right"][(code >> 8) as usize];
        let key = ["", "ArrowLeft", "KeyA", "ArrowRight", "KeyD"][(code & 255) as usize];
        bindings
            .bind_action(Player(0), action, key)
            .expect("the keys are distinct");
    }
    bindings
}
