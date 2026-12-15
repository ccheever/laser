// Wire conversions and execution of K's ordered buffer requests.
#[cfg(debug_assertions)]
use crate::ClusterWork;
use crate::Lamp;
use exact_game_core::{math::Pose, Lens};
use exact_game_render_core::{FrameAt, FrameData};
use g3_native as k;
include!("cell_count.rs");

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Light {
    pub data: [f32; 16],
}
fn pose(p: Pose) -> [u32; 7] {
    let (t, q) = (p.translation, p.rotation);
    [t.x, t.y, t.z, q.x, q.y, q.z, q.w].map(f32::to_bits)
}
fn camera(at: &FrameAt) -> [u32; 17] {
    let lens = at.camera.lens;
    let (tag, param, near) = match lens {
        Lens::Perspective { fov_y, near, .. } => (1, fov_y, near),
        Lens::Orthographic { height, .. } => (2, height, 0.),
        _ => unreachable!(),
    };
    let shift = lens.shift();
    let mut camera = [0; 17];
    camera[..7].copy_from_slice(&[
        tag,
        param.to_bits(),
        near.to_bits(),
        shift.x.to_bits(),
        shift.y.to_bits(),
        at.pixels[0],
        at.pixels[1],
    ]);
    camera[7..14].copy_from_slice(&pose(at.camera.pose));
    let s = at.camera.pose.scale;
    camera[14..].copy_from_slice(&[s.x, s.y, s.z].map(f32::to_bits));
    camera
}
impl Light {
    pub fn new(l: Lamp, cone: [f32; 2], p: Pose) -> Self {
        let lamp = k::G3Lamp {
            red: l.colour[0].to_bits(),
            green: l.colour[1].to_bits(),
            blue: l.colour[2].to_bits(),
            intensity: l.intensity.to_bits(),
            range: l.range.to_bits(),
        };
        let mut row = [0; 16];
        assert!(k::g3_cluster_light(
            &lamp,
            cone[0].to_bits(),
            cone[1].to_bits(),
            &pose(p),
            &mut row
        )
        .unwrap());
        Self {
            data: row.map(f32::from_bits),
        }
    }
}
fn pack(lights: &[Light], dst: &mut Vec<u32>) {
    dst.clear();
    dst.extend(lights.iter().flat_map(|l| l.data.map(f32::to_bits)));
}
pub(crate) struct Grid {
    state: Vec<u32>,
    runs: Vec<u32>,
    data: Vec<u32>,
    lights: Vec<u32>,
    upload: Vec<u8>,
    #[cfg(debug_assertions)]
    pub work: ClusterWork,
}
impl Grid {
    pub fn new() -> Self {
        let bank = |id| vec![0; k::g3_grid_words(id).unwrap() as usize];
        let data = bank(2);
        Self {
            state: bank(0),
            runs: bank(1),
            upload: Vec::with_capacity(data.len() * 4),
            lights: Vec::new(),
            data,
            #[cfg(debug_assertions)]
            work: ClusterWork::default(),
        }
    }
    pub fn update(
        &mut self,
        at: &FrameAt,
        lights: Vec<Light>,
        splits: [f32; 4],
        out: &mut FrameData<'_>,
        force: bool,
    ) {
        pack(&lights, &mut self.lights);
        let w = k::g3_grid_update(
            &camera(at),
            &self.lights,
            &splits.map(f32::to_bits),
            force,
            &mut self.state,
            &mut self.runs,
            &mut self.data,
        )
        .unwrap();
        assert_ne!(self.runs[0], u32::MAX);
        let mut pos = 0;
        for cmd in self.runs[2..2 + self.runs[0] as usize * 3].chunks_exact(3) {
            let end = pos + cmd[2] as usize;
            self.upload.clear();
            self.upload
                .extend(self.data[pos..end].iter().flat_map(|v| v.to_le_bytes()));
            out.write(cmd[0], cmd[1] as u64, &self.upload);
            pos = end;
        }
        assert_eq!(pos as u64 * 4, w.bytes);
        #[cfg(debug_assertions)]
        {
            self.work = ClusterWork {
                visited: w.visited,
                reached: w.reached,
                written: w.written,
                bytes: w.bytes,
                candidates: w.candidates,
                allocations: w.allocations,
                writes: w.writes,
            };
            let overflow = self.runs[1];
            if overflow > 0 {
                eprintln!(
                    "local lights: {overflow} cells exceed fifteen; reduce overlapping ranges"
                );
            }
        }
    }
}
pub(crate) fn nearest(at: &FrameAt, lights: &mut Vec<Light>) {
    let mut flat = Vec::new();
    pack(lights, &mut flat);
    let mut order = vec![0; lights.len() * 3];
    let n = k::g3_cluster_nearest(&camera(at), &flat, &mut order).unwrap();
    assert_ne!(n, u32::MAX);
    *lights = order[..n as usize]
        .iter()
        .map(|&i| lights[i as usize])
        .collect();
}
