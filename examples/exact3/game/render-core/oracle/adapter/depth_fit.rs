use crate::rc_native as k;

impl DepthTargets {
    pub(crate) fn new(names: &'static [&'static str], targets: &[([u32; 2], bool)]) -> Self {
        let mut input = [0; 15];
        for (triple, (size, tiled)) in input.chunks_exact_mut(3).zip(targets) {
            triple.copy_from_slice(&[size[0], size[1], *tiled as u32]);
        }
        let mut data = [0; 13];
        match k::rc_depth_targets_new(
            names.len().try_into().unwrap_or(u32::MAX),
            &input[..targets.len().min(5) * 3],
            &mut data,
        )
        .unwrap()
        {
            0 => Self {
                names: &names[..data[0] as usize],
                sizes: std::array::from_fn(|i| [data[3 * i + 1], data[3 * i + 2]]),
                tiled: std::array::from_fn(|i| data[3 * i + 3] != 0),
                data,
            },
            1 => panic!("declare at most four depth targets, each of a positive size"),
            2 => panic!("declare non-tiled depth targets before tiled depth targets"),
            _ => unreachable!(),
        }
    }
}

pub struct Fitted<'a> {
    pub(crate) targets: &'a DepthTargets,
    pub(crate) cameras: &'a mut [u32; 68],
    pub(crate) tiles: &'a mut [u32; 1345],
}
impl Fitted<'_> {
    pub fn camera(&mut self, n: usize, matrix: [f32; 16]) {
        match k::rc_fitted_camera(
            &self.targets.data,
            n.try_into().unwrap_or(u32::MAX),
            &matrix.map(f32::to_bits),
            self.cameras,
        )
        .unwrap()
        {
            0 => (),
            4 => {
                panic!("depth target {n} is tiled or out of range: use push_tile for tiled targets")
            }
            _ => unreachable!(),
        }
    }
    pub fn push_tile(&mut self, n: usize, matrix: [f32; 16], rect: [u32; 4]) {
        let [x, y, w, h] = rect;
        match k::rc_fitted_push_tile(
            &self.targets.data,
            n.try_into().unwrap_or(u32::MAX),
            &matrix.map(f32::to_bits),
            x,
            y,
            w,
            h,
            self.tiles,
        )
        .unwrap()
        {
            0 => (),
            5 => panic!("depth target {n} is not declared tiled"),
            6 => panic!("at most {MAX_TILES} tiled depth passes may be fitted per frame"),
            7 => panic!(
                "pass `{}` tile [{x}, {y}, {w}, {h}] is outside target extent {:?}",
                self.targets.names[n], self.targets.sizes[n]
            ),
            _ => unreachable!(),
        }
    }
}

pub(crate) fn read_cameras(words: &[u32; 68]) -> [Option<[f32; 16]>; 4] {
    std::array::from_fn(|n| {
        let row = &words[n * 17..];
        (row[0] != 0).then(|| std::array::from_fn(|i| f32::from_bits(row[1 + i])))
    })
}

pub(crate) fn read_tiles(words: &[u32; 1345]) -> impl Iterator<Item = DepthTile> + '_ {
    words[1..]
        .chunks_exact(21)
        .take(words[0] as usize)
        .map(|row| DepthTile {
            target: row[0] as usize,
            rect: row[1..5].try_into().unwrap(),
            camera: std::array::from_fn(|i| f32::from_bits(row[5 + i])),
        })
}
