use crate::{bytecode::rows, ArmsId, DerivesRow, Plan, PlanError};
use alloc::vec::Vec;
use plan_code_k as k;

fn arms(p: &Plan) -> Vec<u32> {
    p.arms.iter().map(|a| a.region.0).collect()
}
pub(crate) fn index(id: Option<ArmsId>) -> u32 {
    // The pin caps all row counts below both reserved values.
    id.map_or(u32::MAX, |x| x.0.min(u32::MAX - 1))
}

impl Plan {
    pub fn unsettled_body(&self, i: u32) -> Option<&DerivesRow> {
        self.derives
            .get(k::plan_unsettled_body(&rows(self), i).unwrap() as usize)
    }
    pub fn read_code<'a>(&'a self, code: &'a [u8]) -> (&'a [u8], Option<Option<ArmsId>>) {
        let i = k::plan_read_code(&rows(self), &self.code, code).unwrap();
        assert_ne!(i, u32::MAX - 1, "invalid alias body");
        self.derives
            .get(i as usize)
            .map_or((code, None), |d| (self.code(d.body), Some(d.owner)))
    }
    pub fn read_code_in<'a, 'f, T>(
        &'a self,
        code: &'a [u8],
        frames: &'f [T],
        region: impl Fn(&T) -> Option<u32>,
    ) -> Option<(&'a [u8], &'f [T])> {
        let rows = rows(self);
        let arms = arms(self);
        let (i, prefix) = frames_in(frames, region, |answer, cursor| {
            k::plan_read_code_in(&rows, &arms, &self.code, code, answer, cursor).unwrap()
        })?;
        Some((
            self.derives
                .get(i as usize)
                .map_or(code, |d| self.code(d.body)),
            prefix,
        ))
    }
    pub fn owner_frames<'f, T>(
        &self,
        frames: &'f [T],
        owner: Option<ArmsId>,
        region: impl Fn(&T) -> Option<u32>,
    ) -> Option<&'f [T]> {
        let arms = arms(self);
        frames_in(frames, region, |answer, cursor| {
            k::plan_owner_frames(&arms, index(owner), answer, cursor).unwrap()
        })
        .map(|x| x.1)
    }
    pub fn frame_cut(&self, reader: Option<ArmsId>, owner: Option<ArmsId>) -> Option<u32> {
        let parents: Vec<_> = self.regions.iter().map(|r| index(r.arm)).collect();
        let wire = |id: Option<ArmsId>| id.map_or(u64::MAX, |x| u64::from(x.0));
        let n = k::plan_code_cut(&arms(self), &parents, wire(reader), wire(owner)).unwrap();
        assert_ne!(n, u32::MAX - 1, "invalid frame reference");
        (n != u32::MAX).then_some(n)
    }
    pub(crate) fn validate_unsettled(&self) -> Result<(), PlanError> {
        let mut dst = [0; 2];
        match k::plan_code_order(&rows(self), &self.code, &mut dst).unwrap() {
            0 => Ok(()),
            1 => Err(PlanError::Truncated {
                needed: dst[0] as usize,
                available: dst[1] as usize,
            }),
            3 => Err(PlanError::DeriveOrder {
                row: dst[0],
                dependency: dst[1],
            }),
            14 => Err(PlanError::BadReference {
                table: "derives",
                row: dst[0],
                field: "owner",
            }),
            _ => panic!("expected validated bytecode"),
        }
    }
}
fn frames_in<T>(
    frames: &[T],
    region: impl Fn(&T) -> Option<u32>,
    step: impl Fn(u64, &mut [u32]) -> u32,
) -> Option<(u32, &[T])> {
    let mut cursor = [u32::MAX, frames.len().try_into().ok()?, 0, 0, 0];
    let mut answer = u64::MAX;
    loop {
        match step(answer, &mut cursor) {
            0 => return Some((cursor[0], &frames[..cursor[1] as usize])),
            1 => answer = region(&frames[cursor[4] as usize]).map_or(u64::MAX, u64::from),
            2 => return None,
            _ => panic!("invalid alias or frame reference"),
        }
    }
}
pub fn is_literal(p: &Plan, body: &[u8]) -> bool {
    match k::plan_is_literal(&rows(p), &p.code, body).unwrap() {
        0 => true,
        15 => false,
        _ => panic!("K traversal refused storage"),
    }
}
