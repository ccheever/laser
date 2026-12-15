use super::*;
use exact_game_physics_3d::{StepError, TriMesh3D};
use std::fmt::Write;
fn bits(x: f32) -> String {
    format!("f32_from_bits({})", x.to_bits())
}

// One saved grid of `cells`, read, split into axes and windowed in K, each
// answer taken from the unmodified crate. Slices one and two floats past
// whole vertices are refused (the K contract for a flattened vertex list),
// and every window also runs on an exact and a one-short destination.
fn shape_case(v: &mut String, name: &str, cells: [u32; 2], origin: [f32; 2], spacing: [f32; 2], h: &[f32]) {
    use crate::field::Grid;
    use exact_game_physics_3d::mesh_windows::Index;
    let mesh = TriMesh3D::heightfield(cells, origin, spacing, h).unwrap();
    let grid = Grid::read(&mesh).unwrap();
    let (vertices, t) = mesh.topology();
    let ids = mesh.triangle_clusters();
    let (n, stride) = (vertices.len(), cells[0] as usize + 1);
    let rows = n / stride;
    let flat: Vec<f32> = vertices.iter().flat_map(|p| [p.x, p.y, p.z]).collect();
    writeln!(v,"pub fn test_hf_shape_{name}() -> bool:\n\tfacets fuel\n\tvar xyz: FixedArray[f32, {}]=fixed_new()\n\tvar tri: FixedArray[u32, {}]=fixed_new()\n\tvar ids: FixedArray[u32, {}]=fixed_new()\n\tvar x: FixedArray[f32, {stride}]=fixed_new()\n\tvar z: FixedArray[f32, {rows}]=fixed_new()\n\tvar dst: FixedArray[u32, {}]=fixed_new()",flat.len()+2,t.len()*3,ids.len(),ids.len()).unwrap();
    for (j, y) in flat.iter().enumerate() {
        writeln!(v, "\txyz[{j}]={}", bits(*y)).unwrap();
    }
    writeln!(v, "\txyz[{}]=9.0\n\txyz[{}]=9.0", flat.len(), flat.len() + 1).unwrap();
    for (j, id) in t.as_flattened().iter().enumerate() {
        writeln!(v, "\ttri[{j}]={id}").unwrap();
    }
    for (j, id) in ids.iter().enumerate() {
        writeln!(v, "\tids[{j}]={id}").unwrap();
    }
    let len = flat.len();
    writeln!(v,"\tif hf_read(xyz: xyz.as_slice().take({len}), tri: tri.as_slice())!={stride}: return false").unwrap();
    for extra in [1, 2] {
        writeln!(v,"\tif hf_read(xyz: xyz.as_slice().take({}), tri: tri.as_slice())!=0: return false",len+extra).unwrap();
        writeln!(v,"\tif hf_axes(xyz: xyz.as_slice().take({}), edit x: x.as_mut_slice(), edit z: z.as_mut_slice(), ids: ids.as_slice())!=0: return false",len+extra).unwrap();
    }
    let kind = if ids.iter().any(|&id| id != 0) { 1 } else { 2 };
    writeln!(v,"\tif hf_axes(xyz: xyz.as_slice().take({len}), edit x: x.as_mut_slice(), edit z: z.as_mut_slice(), ids: ids.as_slice())!={kind}: return false").unwrap();
    for i in 0..stride {
        writeln!(v, "\tif f32_to_bits(x[{i}])!={}: return false", vertices[i].x.to_bits()).unwrap();
    }
    for j in 0..rows {
        writeln!(v, "\tif f32_to_bits(z[{j}])!={}: return false", vertices[j * stride].z.to_bits()).unwrap();
    }
    let span = |o: f32, s: f32, c: u32| {
        let (o, s) = (f64::from(o), f64::from(s));
        [o - 1., o + 0.25 * s, o + s, o + 1.75 * s, o + s * f64::from(c) + 1.]
    };
    let xs = span(origin[0], spacing[0], cells[0]);
    let zs = span(origin[1], spacing[1], cells[1]);
    let mut windows = Vec::new();
    for (i, &a) in xs.iter().enumerate() {
        for &b in &xs[i..] {
            for (j, &c) in [zs[0], zs[1], zs[3], zs[4]].iter().enumerate() {
                for &d in &[zs[0], zs[1], zs[3], zs[4]][j..] {
                    windows.push([a, b, c, d]);
                }
            }
        }
    }
    for [a, b, c, d] in windows {
        let mut expected = Vec::new();
        grid.clusters([[a, b], [c, d]], |id| expected.push(id));
        let call = |take: usize| format!("hf_window(x: x.as_slice(), z: z.as_slice(), ids: ids.as_slice(), flat: {}, left: {a:?}, right: {b:?}, near_z: {c:?}, far_z: {d:?}, edit dst: dst.as_mut_slice().take_mut({take}))", kind == 2);
        writeln!(v, "\tfor k in 0..<dst.len: dst[k]=77").unwrap();
        writeln!(v, "\tif {}!={}: return false", call(ids.len()), expected.len()).unwrap();
        for (j, id) in expected.iter().enumerate() {
            writeln!(v, "\tif dst[{j}]!={id}: return false").unwrap();
        }
        if !expected.is_empty() {
            writeln!(v, "\tfor k in 0..<dst.len: dst[k]=77").unwrap();
            writeln!(v, "\tif {}!={}: return false", call(expected.len()), expected.len()).unwrap();
            for (j, id) in expected.iter().enumerate() {
                writeln!(v, "\tif dst[{j}]!={id}: return false").unwrap();
            }
            writeln!(v, "\tif {}!={}: return false\n\tif dst[0]!={}: return false", call(expected.len() - 1), 0x8000_0000u32 | expected.len() as u32, expected[0]).unwrap();
        }
    }
    writeln!(v, "\treturn true").unwrap();
}
#[test]
fn harvest() {
    let mut v = String::new();
    for (i, (nx, nz, n)) in [
        (0, 1, 0),
        (1, 0, 0),
        (65537, 1, 0),
        (256, 256, 0),
        (1, 2, 5),
        (3, 2, 12),
        (1, 1, 4),
        (u32::MAX, u32::MAX, 0),
    ]
    .into_iter()
    .enumerate()
    {
        let status = match TriMesh3D::heightfield([nx, nz], [0.; 2], [1.; 2], &vec![0.; n]) {
            Ok(_) => 0,
            Err(StepError::Invalid(s)) if s.contains("no cells") => 1,
            Err(StepError::Invalid(s)) if s.contains("65536") => 2,
            Err(StepError::Invalid(s)) if s.contains("samples") => 3,
            _ => panic!(),
        };
        writeln!(v,"pub fn test_hf_count{i}() -> bool:\n\treturn hf_count(nx: {nx}, nz: {nz}, samples: {n})=={status}").unwrap();
    }
    use crate::field::Grid;
    use exact_game_physics_3d::mesh_windows::Index;
    writeln!(v,"pub fn test_hf_registration() -> bool:\n\treturn hf_registration(false)==1 and hf_registration(true)==2").unwrap();
    let mut rng = 731u32;
    let mut cases = vec![
        ([1048577., 0.], [1.; 2], 0.),
        ([0., f32::NAN], [1.; 2], 0.),
        ([0.; 2], [0., 1.], 0.),
        ([0.; 2], [1., f32::INFINITY], 0.),
        ([0.; 2], [1.; 2], f32::NEG_INFINITY),
        ([0.; 2], [1.; 2], -1048577.),
        ([0.; 2], [1.; 2], 1048576.),
        ([1048575., -1048576.], [1.; 2], -0.),
        ([1048576., 0.], [1.; 2], 0.),
        ([0., 1048576.], [1.; 2], 0.),
        ([1., 0.], [1e-10, 1.], 0.),
        ([0., 1.], [1., 1e-10], 0.),
    ];
    for _ in 0..10 {
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        cases.push(([-0., -0.25], [0.3, 0.7], (rng as i32) as f32 / 8192.));
    }
    let k = |x: f32| format!("f32_from_bits({})", x.to_bits());
    for (i, (o, s, y)) in cases.into_iter().enumerate() {
        let h = [y, 1., 2., 3.];
        let status = match TriMesh3D::heightfield([1, 1], o, s, &h) {
            Ok(_) => 0,
            Err(StepError::Invalid(msg)) => {
                [
                    "origin outside",
                    "spacing. Supply",
                    "height. Supply",
                    "extent",
                    "collapse",
                ]
                .iter()
                .position(|needle| msg.contains(needle))
                .unwrap()
                    + 4
            }
            _ => panic!(),
        };
        writeln!(v,"pub fn test_hf_validate{i}() -> bool:\n\tvar h: FixedArray[f32, 4]=fixed_new()\n\th[0]={}\n\th[1]=1.0\n\th[2]=2.0\n\th[3]=3.0\n\treturn hf_validate(nx: 1, nz: 1, ox: {}, oz: {}, sx: {}, sz: {}, h: h.as_slice())=={status}",k(y),k(o[0]),k(o[1]),k(s[0]),k(s[1])).unwrap();
    }
    for (i, h) in [
        [-0., 1., 0., 1., 0.25, 0., 0.25, 0., 1., 0., 1., 0.],
        [0.; 12],
    ]
    .into_iter()
    .enumerate()
    {
        let mesh = TriMesh3D::heightfield([3, 2], [0.; 2], [1.; 2], &h).unwrap();
        let grid = Grid::read(&mesh).unwrap();
        let (vertices, t) = mesh.topology();
        let ids = mesh.triangle_clusters();
        writeln!(v,"pub fn test_hf_mesh{i}() -> bool:\n\tvar h: FixedArray[f32, 12]=fixed_new()\n\tvar xyz: FixedArray[f32, 36]=fixed_new()\n\tvar tri: FixedArray[u32, 36]=fixed_new()\n\tvar ids: FixedArray[u32, 12]=fixed_new()\n\tvar x: FixedArray[f32, 4]=fixed_new()\n\tvar z: FixedArray[f32, 3]=fixed_new()\n\tvar dst: FixedArray[u32, 12]=fixed_new()").unwrap();
        for (j, y) in h.iter().enumerate() {
            writeln!(v, "\th[{j}]={}\n\tids[{j}]={}", k(*y), ids[j]).unwrap();
        }
        writeln!(v,"\tif hf_mesh(nx: 3, nz: 2, ox: 0.0, oz: 0.0, sx: 1.0, sz: 1.0, h: h.as_slice(), edit xyz: xyz.as_mut_slice(), edit tri: tri.as_mut_slice())!=0: return false").unwrap();
        for (j, y) in vertices.iter().flat_map(|p| [p.x, p.y, p.z]).enumerate() {
            writeln!(
                v,
                "\tif f32_to_bits(xyz[{j}])!={}: return false",
                y.to_bits()
            )
            .unwrap();
        }
        for (j, id) in t.as_flattened().iter().enumerate() {
            writeln!(v, "\tif tri[{j}]!={id}: return false").unwrap();
        }
        writeln!(v,"\tif hf_read(xyz: xyz.as_slice(), tri: tri.as_slice())!=4: return false\n\tif hf_axes(xyz: xyz.as_slice(), edit x: x.as_mut_slice(), edit z: z.as_mut_slice(), ids: ids.as_slice())!={}: return false",i+1).unwrap();
        let mut bounds = vec![
            [1., 1.25, 1., 1.],
            [1f64.next_up(), 1.25, 1., 1.],
            [-1., 4., -1., 4.],
            [3., 1., 2., 1.],
        ];
        for a in [-1., 0., 0.25, 1., 2., 2.5, 3., 4.] {
            for b in [-1., 0., 0.25, 1., 2., 2.5] {
                bounds.push([a, a, b, b]);
            }
        }
        for [a, b, c, d] in bounds {
            let mut expected = Vec::new();
            grid.clusters([[a, b], [c, d]], |id| expected.push(id));
            writeln!(v,"\tif hf_window(x: x.as_slice(), z: z.as_slice(), ids: ids.as_slice(), flat: {}, left: {a:?}, right: {b:?}, near_z: {c:?}, far_z: {d:?}, edit dst: dst.as_mut_slice())!={}: return false",i==1,expected.len()).unwrap();
            for (j, id) in expected.iter().enumerate() {
                writeln!(v, "\tif dst[{j}]!={id}: return false").unwrap();
            }
        }
        let mut wrong = t.to_vec();
        wrong.swap(0, 1);
        assert!(Grid::read(&TriMesh3D::seal(vertices.to_vec(), wrong.clone()).unwrap()).is_none());
        for (j, id) in wrong.as_flattened()[..6].iter().enumerate() {
            writeln!(v, "\ttri[{j}]={id}").unwrap();
        }
        writeln!(
            v,
            "\treturn hf_read(xyz: xyz.as_slice(), tri: tri.as_slice())==0"
        )
        .unwrap();
    }
    shape_case(&mut v, "one", [1, 1], [0., 5.], [1., 2.], &[3., -1.5, 0.5, 2.25]);
    shape_case(&mut v, "one_flat", [1, 1], [-2., 5.], [0.5, 2.], &[0.; 4]);
    shape_case(&mut v, "column", [1, 3], [0.5, -3.], [2., 1.], &[1., 2., 0., -1., 4., 3., 0.5, 0.25]);
    shape_case(&mut v, "row", [3, 1], [-1., 7.], [1., 0.5], &[0., 1., 2., 3., 3., 2., 1., 0.]);
    shape_case(&mut v, "square", [2, 2], [1., 1.], [1., 1.], &[0., 1., 0., 2., 3., 2., 0., 1., 0.]);
    let large =
        TriMesh3D::heightfield([256; 2], [-128.; 2], [1.; 2], &vec![0.; 257 * 257]).unwrap();
    let mut visits = Vec::new();
    Grid::read(&large)
        .unwrap()
        .clusters([[0.; 2]; 2], |id| visits.push(id));
    assert_eq!(large.topology().1.len(), 131072);
    assert_eq!(visits, [0]);
    v.push_str(include_str!("boundaries.lsrk"));
    std::fs::write(std::env::var("VECTORS").unwrap(), v).unwrap();
}
