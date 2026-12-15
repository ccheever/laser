// One identical executable source linked first against stock, then
// against the scratch adapter. Its output contains only observed values.
mod examples;
mod picture;
use exact_game_collide::Changes;
use exact_game_core::{data, math::Vec2, Entity, PagedResource};
use exact_game_tiles::*;

fn main() {
    let c = Cell {
        tile: 0x1234,
        flags: SOLID,
    };
    let platform = Cell {
        tile: 3,
        flags: ONE_WAY,
    };
    let legend = [('.', Cell::EMPTY), ('x', c), ('=', platform)];
    let bytes = data::encode(&c);
    println!("cell {bytes:?} {:?}", data::decode::<Cell>(&bytes));
    let before = Layer::from_text([-9, 2], "x.=\n.xx", &legend).unwrap();
    let mut layer = before.clone();
    let rect = Rect {
        min: [-9, 2],
        max: [-6, 4],
    };
    println!(
        "text {:?} {:?} {} {}",
        before.to_text(rect, &legend),
        before.rectangle_work(rect, false),
        before.solid_at([-9, 3]),
        before.platform_at([-7, 3])
    );
    layer.set([-9, 3], Cell::EMPTY);
    layer.set([17, -2], c);
    let bytes = data::encode(&layer);
    // A previous save stored flags before tile in every Cell.
    let mut wire = data::Wire::default();
    wire.record(data::fnv1a(b"Cell"), &[1, 0]);
    let mut swapped = bytes.clone();
    for row in swapped[4..].chunks_exact_mut(200) {
        for cell in row[8..].chunks_exact_mut(3) {
            cell.rotate_right(1);
        }
    }
    let mut reader = data::Reader::evolving(&swapped, &wire);
    let restored = <Layer as data::Data>::decode(&mut reader).unwrap();
    reader.finish().unwrap();
    println!("evolved {:?}", data::encode(&restored));
    let load = data::decode::<Layer>(&bytes).unwrap();
    println!(
        "layer {} {} {} {} {:?} {:?} {:?}",
        layer.chunks(),
        layer.digest(true),
        load == layer,
        layer == before,
        layer.get([17, -2]),
        layer.paged_difference(&before),
        bytes
    );
    let mut reversed = Layer::default();
    for xy in [[17, -2], [-7, 3], [-7, 2], [-8, 2], [-9, 3]] {
        reversed.set(xy, if xy == [-7, 3] { platform } else { c });
    }
    reversed.set([-9, 3], Cell::EMPTY);
    for other in [&before, &load, &reversed] {
        let mut keys = Vec::new();
        layer.changes(other, |key| keys.push(key));
        println!("changes {keys:?}");
    }
    let entity = Entity {
        index: 3,
        generation: 5,
    };
    let mut seen = None;
    for l in [&before, &layer, &load] {
        let ob = Obstacles {
            layer: l,
            entity,
            on: 1,
        };
        let known = ob.changes(&mut seen, &mut |part, lo, hi| {
            println!("changed {:?} {lo:?} {hi:?}", part.as_cell())
        });
        println!("known {known}");
    }
    let start = Vec2::new(16., -1.5);
    let motion = Vec2::new(4., 0.);
    println!(
        "contacts {} {:?} {:?}",
        crosses_top(true, 0., 0.),
        layer.ray(start, Vec2::X, 4.),
        layer.seed_sweep_listed(start, Vec2::ZERO, motion)
    );
    // The alpha bit selects the cutout shader even with no graphics device.
    let mut renderer = exact_game_render_core::Renderer::new(Default::default(), 1, 1);
    renderer.add(Tiles::new(exact_game_2d::Atlas::flat(
        1,
        1,
        &[[10, 20, 30, 125]],
    )));
    println!("shaders {:?}", renderer.shaders());
    picture::vectors();
    examples::vectors();
}
