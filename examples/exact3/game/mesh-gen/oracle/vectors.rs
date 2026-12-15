use exact_game_mesh_gen::linear_rgba;
fn main() {
    cases();
    println!("@export_abi\npub fn test_colour() -> bool:");
    for [r, g, b, a] in [
        [0.9, 0.9, 0.9, 1.],
        [0.15, 0.12, 0.1, 1.],
        [0.08, 0.14, 0.05, 1.],
        [0.45, 0.52, 0.14, 1.],
        [-1., 2., 0.5, f32::NAN],
    ] {
        println!("\tif mg_rgba(r: f32_from_bits({}), g: f32_from_bits({}), b: f32_from_bits({}), a: f32_from_bits({}))!={}: return false",r.to_bits(),g.to_bits(),b.to_bits(),a.to_bits(),u32::from_le_bytes(linear_rgba(r,g,b,a)));
    }
    println!("\treturn true");
}
use exact_game_3d::{Shape, Vertex};
use exact_game_core::math::{sin_cos, Quat, Vec3 as V};
use exact_game_mesh_gen::MeshBuilder;
include!("adapter/message.rs");

fn words(s: &Shape) -> Vec<u32> {
    s.vertices
        .iter()
        .flat_map(|v| {
            let p = v.position;
            let n = v.normal;
            [
                p.x.to_bits(),
                p.y.to_bits(),
                p.z.to_bits(),
                n.x.to_bits(),
                n.y.to_bits(),
                n.z.to_bits(),
                u32::from_le_bytes(v.colour),
            ]
        })
        .collect()
}
fn literal(data: &[u32]) -> String {
    data.iter()
        .flat_map(|v| v.to_le_bytes())
        .map(|x| format!("\\x{x:02x}"))
        .collect()
}
fn code(e: &str) -> u32 {
    if e.contains("heightfield") {
        return 27;
    }
    if e.contains("degenerate") {
        return 74;
    }
    if e.contains("not unit") {
        return 72;
    }
    if e.contains("non-finite position") {
        return 71;
    }
    (1..=26)
        .chain(29..=30)
        .chain(33..=36)
        .chain(41..=46)
        .chain(51..=56)
        .chain([67, 68, 70])
        .find(|&c| message(c, 0, 0, &[], None) == e)
        .unwrap_or_else(|| panic!("{e}"))
}
#[derive(Default)]
struct Case {
    kind: u32,
    p: V,
    q: V,
    a: f32,
    b: f32,
    c: f32,
    d: f32,
    n: u32,
    m: u32,
    col: [u8; 4],
    tip: [u8; 4],
    seed: u32,
    shape: Option<Shape>,
}
fn exercise(name: &str, b: &mut MeshBuilder, s: Case) {
    let (base, prior) = b
        .clone()
        .finish()
        .map(|g| (g.vertices.len(), g.indices.len()))
        .unwrap_or_default();
    let mut src = vec![];
    let mut tri = vec![];
    let mut paint = vec![];
    let Case {
        mut kind,
        p,
        q,
        a,
        b: y,
        c,
        d,
        n,
        m,
        col,
        tip,
        seed,
        shape,
    } = s;
    match kind {
        1 => {
            if a == 0. && y == 0. && c == 0. {
                b.add_box(p, q, col);
            } else {
                b.add_oriented_box(p, q, a, y, c, col);
            }
        }
        2 => {
            b.add_gabled_roof(p, a, y, c, d, col);
        }
        3 => {
            b.add_arched_roof(p, a, y, c, n, col);
        }
        4 => {
            b.add_tapered_cylinder(p, q, a, y, n, m != 0, col);
        }
        5 => {
            b.add_sagging_wire(p, q, a, y, n, m, col);
        }
        6 => {
            b.add_foliage_cluster(p, a, n, [y, c], seed, col, tip);
        }
        7 => {
            let shape = shape.unwrap();
            src = words(&shape);
            tri = shape.indices.clone();
            b.add_shape(
                &shape,
                p,
                Quat {
                    x: a,
                    y,
                    z: c,
                    w: d,
                },
                col,
            );
        }
        8 => {
            let height = |x: f32, z: f32| {
                if n == 4 {
                    0.1 * sin_cos(x * 0.4).0 * sin_cos(z * 0.3).1
                } else if a == 0. {
                    0.25 * x + 0.5 * z
                } else {
                    0.
                }
            };
            let color = |x: f32, y: f32, z: f32| {
                if n == 4 {
                    linear_rgba(
                        ((x + 5.) * 0.1).clamp(0., 1.),
                        ((y + 0.2) * 2.).clamp(0., 1.),
                        ((z + 5.) * 0.1).clamp(0., 1.),
                        1.,
                    )
                } else if a == 0. {
                    [(x * 100.) as u8, (z * 100.) as u8, 42, 255]
                } else {
                    [255; 4]
                }
            };
            match Shape::try_heightfield_bounds([a, y], [c, d], n, m, 1e-5, height) {
                Ok(grid) => {
                    src = words(&grid);
                    tri = grid.indices;
                    paint = grid
                        .vertices
                        .iter()
                        .map(|v| {
                            let p = v.position;
                            u32::from_le_bytes(color(p.x, p.y, p.z))
                        })
                        .collect();
                }
                Err(_) => kind = 9,
            }
            b.add_height_grid([a, y], [c, d], n, m, height, color);
        }
        _ => unreachable!(),
    }
    let (v, t, h, e) = match b.clone().finish() {
        Ok(g) => {
            let v = words(&g);
            let h = v[base * 7..]
                .iter()
                .chain(&g.indices[prior..])
                .fold(14695981039346656037u64, |h, &w| {
                    (h ^ w as u64).wrapping_mul(1099511628211)
                });
            (v.len() - base * 7, g.indices.len() - prior, h, 0)
        }
        Err(e) => {
            println!("// {e}");
            let id = if kind == 9 { 27 } else { code(&e) };
            if id >= 70 {
                (src.len(), tri.len(), 0, id)
            } else {
                (1, 1, 0, id)
            }
        }
    };
    println!("@export_abi\npub fn test_{name}() -> bool:");
    let fs = [p.x, p.y, p.z, q.x, q.y, q.z, a, y, c, d];
    let fields = "xyzuvwabcd"
        .chars()
        .zip(fs)
        .map(|(key, f)| format!("{key}: f32_from_bits({})", f.to_bits()))
        .collect::<Vec<_>>()
        .join(", ");
    println!(
        "\tlet s=MgSpec(kind: {kind}, {fields}, n: {n}, m: {m}, colour: {}, tip: {}, seed: {seed})",
        u32::from_le_bytes(col),
        u32::from_le_bytes(tip)
    );
    for (name, data) in [("src", src), ("tri", tri), ("paint", paint)] {
        println!(
            "\tvar {name}: FixedArray[u32,{}]=fixed_new()",
            data.len().max(1)
        );
        if !data.is_empty() {
            println!(
                "\tlet _=mg_restore(encoded: b\"{}\",edit dst: {name}.as_mut_slice())",
                literal(&data)
            );
        }
        println!("\tlet {name}view={name}.as_slice().take({})", data.len());
    }
    let view = if t == 0 { ".take(0)" } else { "" };
    let t = t.max(1);
    println!("\tvar v: FixedArray[u32,{v}]=fixed_new()\n\tvar t: FixedArray[u32,{t}]=fixed_new()\n\treturn mg_replay(s:,base: {base},prior: {prior},err: {e},hash: {h},src: srcview,tri: triview,paint: paintview,edit v: v.as_mut_slice(),edit t: t.as_mut_slice(){view})");
}
fn cases() {
    let white = linear_rgba(0.9, 0.9, 0.9, 1.);
    let dark = linear_rgba(0.15, 0.12, 0.1, 1.);
    let lo = linear_rgba(0.08, 0.14, 0.05, 1.);
    let hi = linear_rgba(0.45, 0.52, 0.14, 1.);
    let mut builder = MeshBuilder::new();
    macro_rules! add{($name:expr,$k:expr,$($f:ident:$v:expr),*)=>{exercise($name,&mut builder,Case{kind:$k,$($f:$v,)*..Default::default()})}}
    add!("box",1,p:V::Y,q:V::new(2.,1.,1.5),col:white);
    add!("oriented",1,p:V::new(4.,1.,0.),q:V::splat(0.5),a:0.4,b:0.2,c:-0.1,col:white);
    add!("gable",2,p:V::new(0.,2.,0.),a:4.,b:3.,c:1.4,d:0.25,col:dark);
    add!("arch",3,p:V::new(8.,2.,0.),a:5.,b:7.,c:2.2,n:8,col:dark);
    add!("frustum",4,p:V::new(-4.,0.,0.),q:V::new(-4.,8.,0.),a:0.18,b:0.11,n:8,m:1,col:dark);
    add!("wire",5,p:V::new(-4.,7.5,0.),q:V::new(-4.,7.5,-25.),a:0.85,b:0.03,n:12,m:5,col:dark);
    add!("leaves",6,p:V::new(-8.,5.,-4.),a:2.2,b:0.8,c:-0.2,n:5,seed:42,col:lo,tip:hi);
    add!("field",8,a:-5.,b:-5.,c:5.,d:5.,n:4,m:4);
    builder = MeshBuilder::new();
    add!("tuft",7,p:V::new(3.,1.,-2.),b:2.,d:2.,col:[100,200,50,255],shape:Some(Shape::grass_tuft(6,0.4,0.6)));
    add!("bevel",7,p:V::new(-2.,0.5,0.),d:1.,col:[200,100,50,255],shape:Some(Shape::beveled_cuboid(V::splat(0.5),0.1)));
    builder = MeshBuilder::new();
    add!("colours",8,c:2.,d:2.,n:2,m:2);
    let mut seed = 2026u32;
    for i in 0..4 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        add!(&format!("angled{i}"),4,q:V::new(3.,2.,-1.),a:0.1,b:0.3,n:3+seed%9,m:i%2,col:white);
    }
    let max = u32::MAX;
    let bad = V::new(f32::NAN, 0., 0.);
    let wedge = || Some(Shape::wedge(V::ONE));
    let malformed = |idx| {
        Some(Shape {
            vertices: vec![Vertex::new(V::ZERO, V::Y)],
            indices: idx,
        })
    };
    let col = [255; 4];
    macro_rules! check{($name:expr,$k:expr,$($f:ident:$v:expr),*)=>{exercise($name,&mut MeshBuilder::new(),Case{kind:$k,col,$($f:$v,)*..Default::default()})}}
    let empty = MeshBuilder::new().finish().unwrap_err();
    println!("@export_abi\npub fn test_empty() -> bool:\n\tvar state: FixedArray[u32,5]=fixed_new()\n\tvar v: FixedArray[u32,1]=fixed_new()\n\treturn mg_finish(edit state: state.as_mut_slice(),v: v.as_slice(),t: v.as_slice())=={}",code(&empty));
    let near = 1e-5_f32;
    for (name, length, sides) in [
        ("cylinder_below", near.next_down(), 3),
        ("cylinder_at", near, 3),
        ("cylinder_above", near.next_up(), 3),
        ("cylinder_short", 5e-5, 3),
        ("cylinder_two", 1., 2),
        ("cylinder_three", 1., 3),
    ] {
        check!(name,4,q:V::Y * length,a:0.1,b:0.1,n:sides);
    }
    // Four vertices also force the small-loan observer through every
    // chunked finish refusal, including a bad vertex in its second batch.
    let tiny = 1e-10_f32;
    for (name, height) in [
        ("triangle_below", tiny.next_down()),
        ("triangle_at", tiny),
        ("triangle_above", tiny.next_up()),
        ("triangle_small", 5e-10),
        ("chunk_normal", 1.),
        ("chunk_empty", 1.),
    ] {
        let mut vertices = [V::ZERO, V::X, V::Z * height, V::Y]
            .map(|p| Vertex::new(p, V::Y)).to_vec();
        if name == "chunk_normal" {
            vertices[3] = Vertex::new(V::Y, V::ZERO);
        }
        let indices = if name == "chunk_empty" { vec![] } else { vec![0, 1, 2] };
        check!(name,7,d:1.,shape:Some(Shape { vertices, indices }));
    }
    check!("wire_shallow",5,q:V::new(10.,1.,3.),a:0.05,b:0.05,n:4,m:4);
    for (name, scale) in [("area_finite",1e9),("area_infinite",1e20)] {
        let shape = Shape {
            vertices: [V::ZERO, V::X * scale, V::Z * scale].map(|p| Vertex::new(p, V::Y)).to_vec(),
            indices: vec![0, 1, 2],
        };
        check!(name,7,d:1.,shape:Some(shape));
    }
    check!("nan",1,p:bad,q:V::ONE);
    check!("same",4,a:0.2,b:0.1,n:6,m:1);
    check!("radius",4,q:V::Y,b:0.1,n:6,m:1);
    check!("sag",5,q:V::X,a:0.5,n:8,m:4);
    check!("grid",8,a:5.,c:1.,d:2.,n:2,m:2);
    check!("zeroq",7,shape:wedge());
    check!("bad_offset",7,p:V::new(0.,f32::NAN,0.),d:1.,shape:wedge());
    check!("oob",7,d:1.,shape:malformed(vec![0,1,2]));
    check!("badtri",7,d:1.,shape:malformed(vec![0,0]));
    check!("wire_max",5,q:V::X,a:0.1,b:0.01,n:2,m:max);
    check!("segments",5,q:V::X,a:0.1,b:0.01,n:max,m:3);
    check!("cylinder_max",4,q:V::Y,a:0.2,b:0.1,n:max,m:1);
    check!("arch_max",3,a:4.,b:4.,c:2.,n:max);
    check!("foliage_max",6,a:1.,n:max,seed:1,tip:col);
    check!("extent",1,q:bad);
    check!("angle",1,q:V::ONE,a:f32::INFINITY);
    check!("small",1,q:V::ZERO);
    check!("gable_point",2,p:bad);
    check!("gable_nan",2,a:f32::NAN);
    check!("gable_small",2,a:1.);
    check!("arch_point",3,p:bad);
    check!("arch_nan",3,b:f32::NAN);
    check!("arch_small",3,n:1);
    check!("cyl_p",4,p:bad);
    check!("cyl_q",4,q:bad);
    check!("cyl_nan",4,a:f32::NAN);
    check!("wire_p",5,p:bad);
    check!("wire_q",5,q:bad);
    check!("wire_same",5,a:1.,b:1.,n:2,m:3);
    check!("wire_huge",5,q:V::X,a:1.,b:1.,n:max,m:max-1);
    check!("tree_point",6,p:bad);
    check!("tree_small",6,n:0);
    check!("flat",7,d:1.,shape:malformed(vec![0,0,0]));
    check!("normal",7,d:1.,shape:Some(Shape{vertices:vec![Vertex::new(V::ZERO,V::ZERO)],indices:vec![0,0,0]}));
    check!("position",7,d:1.,shape:Some(Shape{vertices:vec![Vertex::new(bad,V::Y)],indices:vec![0,0,0]}));
}
