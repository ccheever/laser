use exact_game_core::{Identity, Sim, Tick, Transform};
use exact_game_guide::{self as g, physics as p, Dot, GuideArgs, GuideGame};
fn code(guide: &str, src: &str) -> usize {
    let Err(error) = g::check_examples(guide, src) else {
        return 0;
    };
    for (i, label) in g::SECTIONS.iter().enumerate() {
        for (offset, msg) in [
            format!("guide source has no '{label}' example"),
            format!("guide source has no end for '{label}' example"),
            format!("guide example '{label}' differs from its compiled source"),
        ]
        .iter()
        .enumerate()
        {
            if error == *msg {
                return i * 3 + offset + 1;
            }
        }
    }
    panic!("{error}")
}
fn main() {
    let l = p::limits();
    println!("pub fn test_shelf() -> bool:");
    for (i, v) in [
        l.max_entity_slots as u64,
        l.max_bodies as u64,
        l.max_colliders as u64,
        l.max_active_pairs as u64,
        l.max_manifolds as u64,
        l.max_touching_pairs as u64,
        l.max_constraint_rows as u64,
        l.max_impacts as u64,
        l.max_scratch_bytes as u64,
        l.max_map_row_slots as u64,
    ]
    .iter()
    .enumerate()
    {
        println!("\tif guide_limits({i})!={v}: return false");
    }
    let mut sim = Sim::new::<p::ShelfGame>((), 1, Identity::default()).unwrap();
    println!("\tvar req:FixedArray[f32,6]=fixed_new()\n\tvar x:f32=-3.0");
    for i in 0..8 {
        if i == 1 {
            p::press(&mut sim, "push");
        }
        if i == 2 {
            p::press(&mut sim, "hop");
        }
        sim.step(1);
        let x = sim.world().resource::<p::Shelf>().paddle_x;
        println!("\tif guide_motion(x:,push:{},hop:{},edit request:req.as_mut_slice())==0: return false\n\tx=req[0]\n\tif f32_to_bits(x)!={}: return false",i>=1,i==2,x.to_bits());
    }
    println!("\treturn true");
    let mut guide = String::new();
    let mut src = String::new();
    println!("pub fn test_chapters() -> bool:");
    let mut ends = vec![];
    for label in g::SECTIONS {
        let body = format!("{label} text\n");
        src += &format!("// guide:{label}\n{body}// guide:{label}:end\n");
        guide += &format!("```rust\n{body}```\n");
        ends.push((src.len(), guide.len()));
    }
    println!("\tlet s=b{src:?}\n\tlet g=b{guide:?}");
    let mut n = 0;
    let mut m = 0;
    for (end, stop) in ends {
        for (x, y) in [(n, m), (end - 5, stop), (end, m)] {
            let c = code(&guide[..y], &src[..x]);
            println!("\tif guide_check(guide:g.take({y}),source:s.take({x}))!={c}: return false");
        }
        n = end;
        m = stop;
    }
    println!(
        "\treturn guide_check(guide:g,source:s)=={}",
        code(&guide, &src)
    );
    println!("pub fn test_guide() -> bool:");
    println!(
        "\tif guide_defaults()!={} or guide_host()!={}: return false",
        GuideArgs::default().dots,
        g::IDENTITY.logic
    );
    let track = g::presentation_track(Tick(0));
    println!("\tif guide_track()!={}: return false", track.ticks);
    let pages = g::paged_values();
    for i in [0, 16, 17, 18, 262143] {
        println!(
            "\tif guide_page(index:{i},snapshot:false)!={}: return false",
            pages.get(i).unwrap()
        );
    }
    let layer = g::tile_level();
    for y in 0..3 {
        for x in 0..5 {
            let id = if layer.solid_at([x, y]) {
                1
            } else if layer.platform_at([x, y]) {
                2
            } else {
                0
            };
            println!("\tif guide_tile(x:{x},y:{y})!={id}: return false");
        }
    }
    let mut seed = 7u64;
    let mut sim = Sim::new::<GuideGame>(
        GuideArgs {
            dots: 64,
            ..Default::default()
        },
        11,
        Identity::default(),
    )
    .unwrap();
    let dots = sim
        .world()
        .query::<&Dot>()
        .iter()
        .map(|(e, _)| e)
        .collect::<Vec<_>>();
    println!("\tvar pt:FixedArray[f32,2]=fixed_new()");
    for (i, &e) in dots.iter().enumerate() {
        let t = sim.world().require::<Transform>(e).0.translation;
        println!("\tif not guide_setup(index:{i},edit point:pt.as_mut_slice()): return false\n\tif f32_to_bits(pt[0])!={} or f32_to_bits(pt[1])!={}: return false",t.x.to_bits(),t.y.to_bits());
    }
    for _ in 0..16 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let dx = (seed as i32) as f32 / 2147483648.;
        let x = sim.world().require::<Transform>(dots[0]).0.translation.x;
        sim.edit(|w| g::drift_every_dot(w, dx));
        let y = sim.world().require::<Transform>(dots[0]).0.translation.x;
        println!("\tif f32_to_bits(guide_shift(x:f32_from_bits({}),dx:f32_from_bits({})))!={}: return false",x.to_bits(),dx.to_bits(),y.to_bits());
    }
    println!("\treturn true");
}
