//! A transcript of what the renderer takes from the foliage producer: shader
//! selections and text, schedules, look reports and the encoded frames of a
//! windy and a calm field. The driver runs it on unmodified Rust and on the K
//! adapter and requires equal transcripts. Two further sequences watch the
//! producer state K owns: a calm field that settles while the deadline K
//! reports could still be in the future (ticks 0 and 1), and one field that
//! turns windy, calm, absent and windy again.
use exact_game_3d::{Atmosphere, CloudShadow, Environment, Fill, SceneLighting, Shadows, Solids, Sun};
use exact_game_core::math::{Pose, Vec3};
use exact_game_core::*;
use exact_game_foliage::{foliage_list, FoliageField, FoliageFieldProducer};
use exact_game_post::{post, Grade, ToneCurve, ToneMap, ViewPost};
use exact_game_render_core::Renderer;
use exact_gpu_device::{Capabilities, Handle, PresentTarget};

fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3))
}

struct Scene<const BLADES: u32, const WINDY: bool>;
impl<const BLADES: u32, const WINDY: bool> Game for Scene<BLADES, WINDY> {
    type Args = ();
    fn registration() -> Registration {
        Registration::new()
            .list(exact_game_3d::list())
            .list(foliage_list())
            .list(exact_game_post::list())
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
    fn present(_: &Read, p: &mut Present, _: &Settings) {
        look(p, BLADES, Some(WINDY))
    }
    fn view(r: &Read, v: &mut ViewTick) {
        camera(r, v)
    }
}

/// 0 windy, 1 calm, 2 no field. The test edits it between steps.
#[derive(Clone, Copy, Default, Data)]
struct Phase {
    value: u32,
}
components! { resources: [Phase], }
struct Phased;
impl Game for Phased {
    type Args = ();
    fn registration() -> Registration {
        Scene::<1, true>::registration().list(list())
    }
    fn setup(w: &mut World, _: &()) {
        w.insert_resource(Phase::default());
    }
    fn tick(_: &mut World, _: &Input, _: &()) {}
    fn present(r: &Read, p: &mut Present, _: &Settings) {
        let windy = match r.resource::<Phase>().value {
            0 => Some(true),
            1 => Some(false),
            _ => None,
        };
        look(p, 1, windy)
    }
    fn view(r: &Read, v: &mut ViewTick) {
        camera(r, v)
    }
}

fn look(p: &mut Present, blades: u32, windy: Option<bool>) {
    let wind = if windy == Some(true) { [0.9, -0.4, 0.35, 2.4] } else { [0.0; 4] };
    let lighting = SceneLighting {
        sun: Sun::new(Vec3::new(0.82, -0.26, 0.52).normalize_or_zero(), 95_000.0).shadows(true),
        fill: Fill::new(Vec3::new(-0.3, -0.8, -0.2), 10_000.0),
        environment: Environment::day(),
        atmosphere: Atmosphere {
            wind,
            ..Atmosphere::default()
        },
        cloud_shadow: CloudShadow::default(),
    };
    let mut field = FoliageField::from_lighting(&lighting, exact_game_terrain::RoadProfile::default());
    field.blade_count = blades;
    p.global(|out| {
        out.instance("sun").look(lighting.sun);
        out.instance("fill").look(lighting.fill);
        out.instance("env").look(lighting.environment);
        if windy.is_some() {
            out.instance("wheat").look(field);
        }
    });
}

fn camera(_: &Read, v: &mut ViewTick) {
    v.camera(Camera::new(
        Pose {
            translation: Vec3::new(0.0, 2.0, 6.0),
            ..Pose::IDENTITY
        },
        Lens::perspective(1.0, 0.2),
    ));
    v.post(Grade {
        exposure: -13.2,
        ..Grade::default()
    });
    v.post(ToneMap {
        curve: ToneCurve::Reinhard,
    });
}

fn setup<G: Game<Args = ()>>(cascades: u32) -> (Sim, View, Renderer) {
    let sim = Sim::new::<G>((), 1, Identity::default()).unwrap();
    let mut view = View::new(
        ViewId(0),
        Size {
            width: 64.0,
            height: 64.0,
        },
        1.0,
    )
    .lit();
    let mut solids = Solids::new();
    solids.shape(exact_game_3d::Shape::cuboid(Vec3::splat(0.5)));
    solids.material(exact_game_3d::Material::new([0.8; 3]));
    solids.shadows(Shadows::new().cascades(cascades.max(1)).size(256).distance(80.0));
    let mut renderer = Renderer::new(Capabilities::default(), 1, 1);
    renderer.add(solids);
    renderer.add(FoliageFieldProducer::new(cascades));
    renderer.add(post!(lit; builtins));
    (sim, view, renderer)
}

fn frame(renderer: &mut Renderer, sim: &Sim, view: &View) -> String {
    let frame = renderer.frame(sim, view, 1.0, PresentTarget::SharedTexture(Handle::new(0, 1)));
    let bytes = exact_gpu_device::encode(&frame);
    format!("frame {} {:016x}", bytes.len(), fnv(&bytes))
}

/// Tick, wants before the frame, look report, frame, wants after it.
fn step(renderer: &mut Renderer, sim: &mut Sim, view: &mut View, n: u64) -> String {
    renderer.advance(sim, &mut [&mut *view], n, &Settings::default());
    let before = renderer.wants_frame(sim, view);
    let report = renderer.report(sim, view, 1.0);
    let frame = frame(renderer, sim, view);
    let after = renderer.wants_frame(sim, view);
    format!("tick {} wants {before} report {report:?} {frame} then wants {after}", sim.tick().0)
}

fn scene<const BLADES: u32, const WINDY: bool>(cascades: u32, lines: &mut Vec<String>) {
    let (mut sim, mut view, mut renderer) = setup::<Scene<BLADES, WINDY>>(cascades);
    let tag = format!("blades {BLADES} windy {WINDY} cascades {cascades}");
    for step in 0..3 {
        renderer.advance(&mut sim, &mut [&mut view], 1 + step, &Settings::default());
        lines.push(format!("{tag} step {step} wants {}", renderer.wants_frame(&sim, &view)));
        lines.push(format!("{tag} step {step} report {:?}", renderer.report(&sim, &view, 1.0)));
        lines.push(format!("{tag} step {step} {}", frame(&mut renderer, &sim, &view)));
    }
}

fn calm_early(cascades: u32, lines: &mut Vec<String>) {
    let (mut sim, mut view, mut renderer) = setup::<Scene<1, false>>(cascades);
    for n in [0, 0, 1, 0, 1] {
        lines.push(format!("calm cascades {cascades} {}", step(&mut renderer, &mut sim, &mut view, n)));
    }
}

fn phased(cascades: u32, lines: &mut Vec<String>) {
    let (mut sim, mut view, mut renderer) = setup::<Phased>(cascades);
    for phase in [0, 0, 1, 1, 2, 2, 0, 0] {
        sim.edit(|w| w.resource_mut::<Phase>().value = phase);
        lines.push(format!("phase {phase} cascades {cascades} {}", step(&mut renderer, &mut sim, &mut view, 1)));
    }
}

#[test]
fn port_frames() {
    let mut lines = Vec::new();
    for cascades in 0..=3u32 {
        let mut r = Renderer::new(Capabilities::default(), 1, 1);
        r.record_selections().unwrap();
        r.add(FoliageFieldProducer::new(cascades));
        lines.push(format!("selections {cascades} {:?}", r.selections()));
        for s in r.shaders() {
            lines.push(format!("shader {cascades} {} {:016x}", s.name, fnv(s.text.as_bytes())));
        }
    }
    for cascades in [0, 3] {
        scene::<40_000, true>(cascades, &mut lines);
        scene::<1, false>(cascades, &mut lines);
        calm_early(cascades, &mut lines);
        phased(cascades, &mut lines);
    }
    std::fs::write(std::env::var("PORT_FRAMES").unwrap(), lines.join("\n") + "\n").unwrap();
}
