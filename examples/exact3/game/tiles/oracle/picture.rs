use exact_game_2d::Atlas;
use exact_game_core::*;
use exact_game_render_core::Renderer;
use exact_game_tiles::{chunk_report, Cell, Layer, TileLayer, Tiles};
struct Scene;
impl Game for Scene {
    type Args = ();
    fn registration() -> Registration {
        Registration::new()
            .list(exact_game_tiles::list())
            .paged::<Layer>()
    }
    fn setup(w: &mut World, _: &()) {
        w.insert_resource(Layer::default());
    }
    fn tick(_: &mut World, _: &Input, _: &()) {}
    fn view(_: &Read, v: &mut ViewTick) {
        v.camera(Camera::new(math::Pose::IDENTITY, Lens::orthographic(64.)));
    }
    fn present(w: &Read, p: &mut Present, _: &Settings) {
        p.global(|out| {
            let l = TileLayer::new(&out.resource::<Layer>(w));
            out.instance("tiles").look(l);
        });
    }
}
pub fn vectors() {
    let mut sim = Sim::new::<Scene>((), 0, Identity::default()).unwrap();
    let tiles = Tiles::new(Atlas::flat(1, 2, &[[255; 4], [0, 255, 0, 255]]));
    #[cfg(debug_assertions)]
    let work = tiles.counter();
    let index = tiles.report_index();
    let mut r = Renderer::new(Default::default(), 1, 1);
    r.add(tiles);
    let mut v = View::new(
        ViewId(0),
        Size {
            width: 128.,
            height: 128.,
        },
        1.,
    );
    for (i, (x, tile)) in [(0, 1), (0, 2), (-1, 1), (1, 1), (1, 0), (0, 1)]
        .into_iter()
        .enumerate()
    {
        let mut layer = Layer::default();
        if tile != 0 {
            for p in [[x * 8, 0], [x * 8 + 2, 1]] {
                layer.set(p, Cell { tile, flags: 12 });
            }
        }
        sim.edit(|w| w.insert_resource(layer));
        r.advance(&mut sim, &mut [&mut v], 0, &Settings::default());
        #[cfg(debug_assertions)]
        println!("work {}", work.get());
        let mut report = r.report(&sim, &v, 1.);
        let chunks = chunk_report(&report.seen, &index);
        println!("pub fn test_picture_{i}() -> bool:\n\tvar groups: FixedArray[i32,16]=fixed_new()\n\tvar rect: FixedArray[f32,4]=fixed_new()\n\tvar used: u32=0");
        for seen in &report.seen {
            for (j, f) in seen.placed.rect.iter().enumerate() {
                println!("\trect[{j}]=f32_from_bits({})", f.to_bits())
            }
            println!("\tused=gt_report(producer: b\"tiles\",known: true,owner: 0,x: {x},y: 0,rect: rect.as_slice(),edit groups: groups.as_mut_slice(),used:)");
        }
        println!("\tif used!={}: return false", chunks.len());
        for (j, ch) in chunks.iter().enumerate() {
            println!(
                "\tif groups[{}]!= {} or groups[{}]!={}: return false",
                j * 8 + 1,
                ch.chunk[0],
                j * 8 + 3,
                ch.tiles
            );
            for (a, f) in ch.rect.iter().enumerate() {
                println!(
                    "\tif groups[{}]!= {}: return false",
                    j * 8 + 4 + a,
                    f.to_bits() as i32
                )
            }
        }
        println!(
            "\treturn gt_replay_picture(x: {x},tile: {tile},visible: {})",
            report.seen.len()
        );
        if i == 0 {
            let z = [0., -0., -0., 0.];
            let nz = [-0., 0., 0., -0.];
            let nan = [f32::NAN; 4];
            for (case, rects) in [
                [z, nz],
                [nz, z],
                [nan, z],
                [z, nan],
                [nan, nan],
                [[2., -4., 7., 8.], [-1., -3., 9., 7.]],
            ]
            .into_iter()
            .enumerate()
            {
                println!("pub fn test_rect_union_{case}() -> bool:\n\tvar groups: FixedArray[i32,8]=fixed_new()\n\tvar rect: FixedArray[f32,4]=fixed_new()\n\tvar used: u32=0");
                for (seen, rect) in report.seen.iter_mut().zip(rects) {
                    seen.placed.rect = rect;
                    for (j, f) in rect.iter().enumerate() {
                        println!("\trect[{j}]=f32_from_bits({})", f.to_bits());
                    }
                    println!("\tused=gt_report(producer: b\"tiles\",known: true,owner: 0,x: 0,y: 0,rect: rect.as_slice(),edit groups: groups.as_mut_slice(),used:)");
                }
                let union = chunk_report(&report.seen, &index);
                assert_eq!(union.len(), 1);
                for (j, f) in union[0].rect.iter().enumerate() {
                    let k = j + 4;
                    if f.is_nan() {
                        println!("\tlet v{k}=f32_from_bits(as_u32(groups[{k}]))\n\tif v{k}==v{k}: return false");
                    } else {
                        println!("\tif groups[{k}]!= {}: return false", f.to_bits() as i32);
                    }
                }
                println!("\treturn used==1 and groups[3]=={}", union[0].tiles);
            }
        }
    }
}

// Exercise both builds of the producer against the stock renderer. The
// two cells use the same positions and flags as the computed-atlas trace.
pub fn kept<const WAIT: bool>(catalogue: Vec<u8>, digest: u64, bytes: Vec<u8>) {
    use exact_game_asset::{Arrival, Shelf, Texture};
    let shelf = Shelf::default();
    let mut arrival = Arrival::begin(&shelf, catalogue, 4096).unwrap();
    let mut renderer = Renderer::new(Default::default(), 1, 1);
    renderer.add(Tiles::of_with::<WAIT>(&shelf, Texture(10)));
    let mut sim = Sim::new::<Scene>((), 1, Identity::default()).unwrap();
    let mut layer = Layer::default();
    for at in [[0, 0], [2, 1]] {
        layer.set(at, Cell { tile: 1, flags: 12 });
    }
    sim.edit(|w| w.insert_resource(layer));
    let mut view = View::new(
        ViewId(0),
        Size {
            width: 128.,
            height: 128.,
        },
        1.,
    );
    sim.present(&Settings::default());
    sim.view(&mut view, &Settings::default());
    let mut syncs = 0;
    if WAIT {
        renderer.sync(&sim, &[&view]);
        syncs += 1;
    }
    arrival.record(digest, bytes).unwrap();
    arrival
        .step(&mut |target, rect, src| exact_game_2d::write_rows(&mut renderer, target, rect, src))
        .unwrap();
    renderer.sync(&sim, &[&view]);
    syncs += 1;
    let report = renderer.report(&sim, &view, 1.);
    let tint = report.seen[0].placed.tint;
    assert!(report.seen.iter().all(|s| s.placed.tint == tint));
    let raw: String = tint.iter().map(|b| format!("\\x{b:02x}")).collect();
    println!("pub fn test_kept_{WAIT}() -> bool:\n\tvar kept: FixedArray[u64,2]=fixed_new()");
    println!("\tif not gt_kept(texture: 10,wait: {WAIT},edit kept: kept.as_mut_slice()) or kept[0]!=10: return false");
    println!("\tvar syncs: u32=0\n\tvar step: u32=0\n\tfor i in 0..<5:");
    println!(
        "\t\tstep=gt_arrival(wait: kept[1]==2,completed: step,ok: true)\n\t\tif step==5: break"
    );
    println!("\t\tif step==1 or step==4:\n\t\t\tlet write=gt_sync(mode: kept[1],flags: 0,completed: 0,ok: true)");
    println!("\t\t\tif write!=2 or gt_sync(mode: kept[1],flags: 0,completed: write,ok: true)!=3: return false\n\t\t\tsyncs+=1");
    println!("\tif step!=5 or syncs!={syncs}: return false");
    println!(
        "\treturn gt_replay_picture(x: 0,tile: 1,visible: gt_arrived(tint: b\"{raw}\",count: {}))",
        report.seen.len()
    );
}

#[cfg(debug_assertions)]
pub fn unchecked(catalogue: Vec<u8>) {
    use exact_game_asset::{Arrival, Shelf, Texture};
    let shelf = Shelf::default();
    let _arrival = Arrival::begin(&shelf, catalogue, 4096).unwrap();
    let mut renderer = Renderer::new(Default::default(), 1, 1);
    let mut producer = Tiles::of(&shelf, Texture(10));
    let work = producer.picture_work();
    producer.seed_cells_unchecked();
    renderer.add(producer);
    let mut sim = Sim::new::<Scene>((), 1, Identity::default()).unwrap();
    let mut layer = Layer::default();
    layer.set(
        [0, 0],
        Cell {
            tile: 65535,
            flags: 0,
        },
    );
    sim.edit(|w| w.insert_resource(layer));
    sim.present(&Settings::default());
    renderer.sync(&sim, &[]);
    println!("unchecked work {}", work.get());
}
