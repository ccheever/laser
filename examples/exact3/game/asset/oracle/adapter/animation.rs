use crate::model::ModelRecord;
use crate::Refused;
use crate::{
    k,
    model::{row, wide},
    result,
};

impl Curve<'_> {
    pub fn len(self) -> usize {
        k::ga_count(u32::try_from(self.0.len()).unwrap(), 12).unwrap() as usize
    }
    pub fn is_empty(self) -> bool {
        k::ga_curve_empty(self.0).unwrap()
    }
    pub fn key(self, i: usize) -> Option<CurveKey> {
        let a = row::<14>(self.0, i, false)?;
        let f = a.map(f32::from_bits);
        Some(CurveKey {
            tick: a[0],
            interpolation: a[1],
            value: f[2..6].try_into().unwrap(),
            out: f[6..10].try_into().unwrap(),
            into: f[10..14].try_into().unwrap(),
        })
    }
}
impl<'a> AnimationClip<'a> {
    pub fn node_count(self) -> u32 {
        k::ga_count(u32::try_from(self.curves.len()).unwrap(), 11).unwrap()
    }
    pub fn curve(self, node: u32, track: u32) -> Option<Curve<'a>> {
        let mut span = [0; 2];
        k::ga_curve(
            self.curves,
            node,
            track,
            u32::try_from(self.keys.len()).unwrap(),
            &mut span,
        )
        .unwrap()
        .then(|| Curve(&self.keys[span[0] as usize..span[1] as usize]))
    }
}
fn pose(a: [u32; 14]) -> Pose {
    let f = a.map(f32::from_bits);
    Pose {
        translation: Vec3::new(f[4], f[5], f[6]),
        rotation: Quat {
            x: f[7],
            y: f[8],
            z: f[9],
            w: f[10],
        },
        scale: Vec3::new(f[11], f[12], f[13]),
    }
}
fn ranges(b: &[u8]) -> Result<[u32; 28], Refused> {
    crate::count(b.len())?;
    let mut spans = [0; 15];
    result(k::ga_animation(b, &mut spans).unwrap())?;
    let mut pairs = [0; 28];
    result(k::ga_view(&spans, u32::try_from(b.len()).unwrap(), &mut pairs).unwrap())?;
    Ok(pairs)
}
impl<'a> AnimatedModel<'a> {
    pub fn read(b: &'a [u8]) -> Result<Self, Refused> {
        let s = ranges(b)?;
        let view = |i: usize| &b[s[2 * i] as usize..s[2 * i + 1] as usize];
        Ok(Self {
            geometry: ModelRecord {
                sections: std::array::from_fn(view),
            },
            sections: std::array::from_fn(|i| view(6 + i)),
        })
    }
    pub fn node_count(self) -> u32 {
        k::ga_count(u32::try_from(self.sections[0].len()).unwrap(), 6).unwrap()
    }
    pub fn joint_count(self) -> u32 {
        k::ga_count(u32::try_from(self.sections[1].len()).unwrap(), 7).unwrap()
    }
    pub fn clip_count(self) -> u32 {
        k::ga_count(u32::try_from(self.sections[2].len()).unwrap(), 8).unwrap()
    }
    fn text(self, at: u32, len: u32) -> &'a str {
        std::str::from_utf8(&self.sections[7][at as usize..][..len as usize]).unwrap()
    }
    pub fn node(self, i: u32) -> Option<RigNode<'a>> {
        let a = row::<14>(self.sections[0], i as _, false)?;
        Some(RigNode {
            parent: a[0],
            source: a[1],
            name: self.text(a[2], a[3]),
            rest: pose(a),
        })
    }
    pub fn rest_pose(self, i: u32) -> Option<Pose> {
        Some(pose(row(self.sections[0], i as _, false)?))
    }
    pub fn parent(self, i: u32) -> Option<u32> {
        Some(row::<14>(self.sections[0], i as _, false)?[0])
    }
    pub fn joint(self, i: u32) -> Option<Joint> {
        let a = row::<14>(self.sections[1], i as _, false)?;
        Some(Joint {
            node: a[0],
            parent: a[1],
            inverse_bind: Matrix(std::array::from_fn(|j| {
                std::array::from_fn(|k| f32::from_bits(a[2 + j * 4 + k]))
            })),
        })
    }
    pub fn binding(self, i: u32) -> Option<Binding> {
        let [node, weights] = row(self.sections[3], i as _, false)?;
        Some(Binding { node, weights })
    }
    pub fn weights(self, i: u32) -> Option<Weights> {
        let a = row::<5>(self.sections[4], i as _, false)?;
        Some(Weights {
            joints: a[0].to_le_bytes(),
            weights: std::array::from_fn(|j| f32::from_bits(a[1 + j])),
        })
    }
    pub fn clip(self, i: u32) -> Option<AnimationClip<'a>> {
        let a = row::<6>(self.sections[2], i as _, false)?;
        let size = k::ga_clip_stride(self.node_count()).unwrap();
        let p = k::ga_section(self.sections[5], i, size).unwrap() as usize;
        Some(AnimationClip {
            name: self.text(a[0], a[1]),
            id: wide(a[2], a[3]),
            length: a[4],
            curves: &self.sections[5][p..][..size as usize],
            keys: self.sections[6],
        })
    }
}
pub fn clip_id(s: &str) -> u64 {
    k::ga_hash(s.as_bytes()).unwrap()
}
