use crate::{k, result};

pub(crate) fn row<const N: usize>(b: &[u8], i: usize, material: bool) -> Option<[u32; N]> {
    let mut a = [0; N];
    k::ga_row_words(b, i.try_into().ok()?, material as _, &mut a)
        .unwrap()
        .then_some(a)
}
pub(crate) fn wide(lo: u32, hi: u32) -> u64 {
    lo as u64 | ((hi as u64) << 32)
}
impl<'a> ModelRecord<'a> {
    pub fn read(b: &'a [u8]) -> Result<Self, Refused> {
        crate::count(b.len())?;
        let mut s = [0; 7];
        result(k::ga_model(b, &mut s).unwrap())?;
        Ok(Self {
            sections: std::array::from_fn(|i| &b[s[i] as usize..s[i + 1] as usize]),
        })
    }
    pub fn vertices(&self) -> &'a [u8] {
        let bytes = self.sections[0];
        &bytes[..k::ga_stream(bytes, 0).unwrap() as usize]
    }
    pub fn indices(&self) -> &'a [u8] {
        let bytes = self.sections[1];
        &bytes[..k::ga_stream(bytes, 1).unwrap() as usize]
    }
    pub fn counts(&self) -> [u32; 6] {
        std::array::from_fn(|i| {
            k::ga_count(u32::try_from(self.sections[i].len()).unwrap(), i as _).unwrap()
        })
    }
    pub fn part(&self, i: u32) -> Option<Part> {
        let a = row::<12>(self.sections[2], i as _, false)?;
        Some(Part {
            vertices: [a[0], a[1]],
            indices: [a[2], a[3]],
            material: a[4],
            bounds: std::array::from_fn(|j| {
                std::array::from_fn(|k| f32::from_bits(a[6 + 3 * j + k]))
            }),
        })
    }
    pub fn material(&self, i: u32) -> Option<Material> {
        let a = row::<24>(self.sections[3], i as _, true)?;
        let f = a.map(f32::from_bits);
        Some(Material {
            base: f[..4].try_into().unwrap(),
            emissive: f[4..7].try_into().unwrap(),
            metallic: f[7],
            roughness: f[8],
            cutoff: f[9],
            flags: a[10],
            normal_scale: f[22],
            occlusion_strength: f[23],
            pictures: std::array::from_fn(|j| [a[12 + j * 2], a[13 + j * 2]]),
        })
    }
    pub fn node(&self, i: u32) -> Option<Node> {
        let a = row::<20>(self.sections[4], i as _, false)?;
        Some(Node {
            name: wide(a[0], a[1]),
            parent: a[2],
            mesh: a[3],
            matrix: std::array::from_fn(|j| f32::from_bits(a[j + 4])),
        })
    }
    pub fn picture(&self, i: u32) -> Option<u64> {
        let [lo, hi] = row(self.sections[5], i as _, false)?;
        Some(wide(lo, hi))
    }
}
pub fn write(
    vertices: &[u8],
    indices: &[u32],
    parts: &[Part],
    materials: &[Material],
    nodes: &[Node],
    pictures: &[u64],
) -> Result<Vec<u8>, Refused> {
    for (count, stride) in [
        (vertices.len(), 1),
        (indices.len(), 1),
        (parts.len(), 11),
        (materials.len(), 23),
        (nodes.len(), 20),
        (pictures.len(), 1),
    ] {
        crate::capacity(count, stride, 0)?;
    }
    let mut p = vec![];
    for part in parts {
        p.extend(part.vertices);
        p.extend(part.indices);
        p.push(part.material);
        p.extend(part.bounds.into_iter().flatten().map(f32::to_bits));
    }
    let mut m = vec![];
    for a in materials {
        m.extend(a.base.map(f32::to_bits));
        m.extend(a.emissive.map(f32::to_bits));
        m.extend([a.metallic, a.roughness, a.cutoff].map(f32::to_bits));
        m.push(a.flags);
        m.extend(a.pictures.into_iter().flatten());
        m.extend([a.normal_scale, a.occlusion_strength].map(f32::to_bits));
    }
    let mut n = vec![];
    for node in nodes {
        n.extend([
            node.name as u32,
            (node.name >> 32) as u32,
            node.parent,
            node.mesh,
        ]);
        n.extend(node.matrix.map(f32::to_bits));
    }
    crate::output(|dst, need| {
        k::ga_write_model(vertices, indices, &p, &m, &n, pictures, dst, need).unwrap()
    })
}
