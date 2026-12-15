use crate::ffi::{k::*, CGGlyph, CtFont};
pub(crate) enum FaceSafety {
    Unsafe,
    OpenType {
        state: Vec<u64>,
        #[cfg(test)]
        touched: Set,
        #[cfg(test)]
        space_left_pairs: Vec<u16>,
        #[cfg(test)]
        space_right_pairs: Vec<u16>,
    },
}
#[cfg(test)]
pub(crate) struct Set(Vec<u64>);
#[cfg(test)]
impl Set {
    fn contains(&self, gid: u16) -> bool {
        ct_member(&self.0, 0, gid.into()).unwrap()
    }
}
pub(crate) struct FaceCert {
    pub(crate) safety: FaceSafety,
    pub(crate) left_overhang: Vec<u8>,
}
impl FaceCert {
    pub(crate) fn analyze(font: &CtFont) -> Self {
        Self {
            safety: analyze_face_tables(font),
            left_overhang: vec![],
        }
    }
    fn proof(&self, kind: u32, p: u16, c: u16) -> u32 {
        let a = match &self.safety {
            FaceSafety::Unsafe => &[][..],
            FaceSafety::OpenType { state, .. } => state.as_slice(),
        };
        ct_proof(a, kind, p.into(), c.into()).unwrap()
    }
    pub(crate) fn is_glyph_untouched(&self, gid: u16) -> bool {
        self.proof(0, 0, gid) != 0
    }
    pub(crate) fn is_space_pair_safe(&self, p: u16, c: u16, cur: bool) -> bool {
        self.proof(if cur { 1 } else { 2 }, p, c) != 0
    }
    pub(crate) fn opentype_safe_space_gid(&self) -> Option<u16> {
        u16::try_from(self.proof(5, 0, 0)).ok()
    }
    pub(crate) fn is_hyphen_right_safe(&self, p: u16, c: u16) -> bool {
        self.proof(3, p, c) != 0
    }
    pub(crate) fn is_clean_base_barrier(&self, c: u16) -> bool {
        self.proof(4, 0, c) != 0
    }
    pub(crate) fn cached_zero_left_overhang(&self, gid: u16) -> Option<bool> {
        match ct_bounds_query(&self.left_overhang, gid.into()).unwrap() {
            1 => Some(true),
            2 => Some(false),
            _ => None,
        }
    }
    pub(crate) fn ensure_left_overhangs(&mut self, font: &CtFont, missing: &[u16]) {
        let ids: Vec<_> = missing.iter().copied().map(u32::from).collect();
        let n = ct_bounds_size(&ids).unwrap() as usize;
        if n == 0 {
            return;
        }
        if n > self.left_overhang.len() {
            self.left_overhang.resize(n, 0);
        }
        let xs: Vec<_> = font
            .bounding_rects(missing)
            .iter()
            .map(|r| r.origin.x.to_bits())
            .collect();
        assert!(ct_bounds_commit(&ids, &xs, &mut self.left_overhang).unwrap());
    }
    pub(crate) fn has_zero_left_overhang(&mut self, font: &CtFont, gid: u16) -> bool {
        if self.cached_zero_left_overhang(gid).is_none() {
            self.ensure_left_overhangs(font, &[gid]);
        }
        self.cached_zero_left_overhang(gid).unwrap_or(false)
    }
}
fn analyze_face_tables(font: &CtFont) -> FaceSafety {
    let mut done = 0;
    let mut found = false;
    let mut tables = [None, None, None, None];
    loop {
        done = ct_face_request(done, found, false).unwrap();
        match done {
            0 => return FaceSafety::Unsafe,
            1..=3 => found = font.has_table([*b"morx", *b"mort", *b"kerx"][done as usize - 1]),
            4..=7 => {
                let i = done as usize - 4;
                tables[i] = font.table([*b"cmap", *b"kern", *b"GPOS", *b"GSUB"][i]);
                found = tables[i].is_some();
            }
            8 => break,
            _ => unreachable!(),
        }
    }
    let [c, k, p, s] = tables.each_ref().map(|x| x.as_ref().map(|d| d.bytes()));
    analyze_raw_tables_with_hyphen(
        c.and_then(|d| cmap_gid(d, 32)),
        c.and_then(|d| cmap_gid(d, 45)),
        k,
        p,
        s,
    )
}
#[cfg(test)]
fn analyze_raw_tables(
    sp: Option<u16>,
    k: Option<&[u8]>,
    p: Option<&[u8]>,
    s: Option<&[u8]>,
) -> FaceSafety {
    analyze_raw_tables_with_hyphen(sp, None, k, p, s)
}
fn analyze_raw_tables_with_hyphen(
    sp: Option<u16>,
    hy: Option<u16>,
    k: Option<&[u8]>,
    p: Option<&[u8]>,
    s: Option<&[u8]>,
) -> FaceSafety {
    let mut state = vec![0; ct_face_slots().unwrap() as usize];
    let present = k.is_some() as u32 | ((p.is_some() as u32) << 1) | ((s.is_some() as u32) << 2);
    if !ct_analyze(
        sp.map(u32::from).unwrap_or(65536),
        hy.map(u32::from).unwrap_or(65536),
        present,
        k.unwrap_or_default(),
        p.unwrap_or_default(),
        s.unwrap_or_default(),
        &mut state,
    )
    .unwrap()
    {
        return FaceSafety::Unsafe;
    }
    #[cfg(test)]
    let members = |i| {
        (0..=u16::MAX)
            .filter(|&g| ct_member(&state, i, g.into()).unwrap())
            .collect()
    };
    FaceSafety::OpenType {
        #[cfg(test)]
        touched: Set(state.clone()),
        #[cfg(test)]
        space_left_pairs: members(4),
        #[cfg(test)]
        space_right_pairs: members(5),
        state,
    }
}
pub(crate) fn cmap_gid(d: &[u8], cp: u32) -> Option<CGGlyph> {
    u16::try_from(ct_gid(d, cp).unwrap()).ok()
}
pub(crate) fn cmap_ascii_mask(d: &[u8]) -> Option<[u64; 2]> {
    let mut a = [0; 2];
    ct_ascii(d, &mut a).unwrap().then_some(a)
}
pub(crate) fn is_safe_cjk_or_kana_slice(c: char) -> bool {
    ct_cjk(c as u32).unwrap()
}
pub(crate) fn is_safe_thai_base(c: char) -> bool {
    ct_thai(c as u32).unwrap()
}
pub(crate) fn is_safe_space_neighbor(c: char) -> bool {
    ct_neighbor(c as u32).unwrap()
}
