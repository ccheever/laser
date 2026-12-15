use super::*;
use exact_game_physics_3d::{StepError, TriMesh3D};
use std::fmt::Write;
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
