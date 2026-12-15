use col_boundary as k;
use exact_collection_api::{Collection, Holding, Refusal, Row, Scalar, Wire};
pub(super) const BYTES: usize = 50;
pub(super) const SPACES_BYTES: usize = 58;
pub(super) enum Load {
    First,
    Reload { retired: [Option<u32>; 2] },
    Retry,
}

#[derive(Clone, Copy)]
pub struct Checkpoint {
    pub id: u64,
    pub page: u32,
    pub next: bool,
    pub rows: [u8; 32],
    private: [u64; 3],
}
impl Checkpoint {
    pub fn new(id: u64, page: u32, next: bool, rows: [u8; 32]) -> Self {
        let mut state = [0; 8];
        assert!(k::col_checkpoint_new(id, page, next, &mut state).unwrap());
        Self::unpack(state, rows)
    }
    pub(super) fn words(&self) -> [u64; 8] {
        let [offset, active, staging] = self.private;
        [
            self.id,
            self.page.into(),
            self.next.into(),
            offset,
            active,
            staging,
            0,
            0,
        ]
    }
    pub(super) fn unpack(w: [u64; 8], rows: [u8; 32]) -> Self {
        Self {
            id: w[0],
            page: u32::try_from(w[1]).expect("collection ABI range"),
            next: w[2] != 0,
            rows,
            private: [w[3], w[4], w[5]],
        }
    }
    pub fn matches_rows(self, rows: &[Row]) -> Result<bool, Refusal> {
        Ok(k::col_matches_rows(&wire(rows)?, &self.rows).unwrap())
    }
    pub(super) fn receipt(self) -> Vec<u8> {
        let mut bytes = vec![0; 33];
        assert!(k::col_receipt(&self.rows, self.next, &mut bytes).unwrap());
        bytes
    }
    pub(super) fn staged_earlier(self, previous: Option<Self>) -> Option<u32> {
        std::num::NonZeroU32::new(k::col_earlier(self.id, self.page, &previous?.words()).unwrap())
            .map(|v| v.get())
    }
    pub(super) fn active(self) -> u32 {
        u32::try_from(self.private[1]).expect("collection ABI range")
    }
    pub(super) fn target(self) -> u32 {
        k::col_target(self.active(), u32::try_from(self.private[2]).expect("collection ABI range")).unwrap()
    }
    pub(super) fn reloaded(self) -> bool {
        k::col_reloaded(self.active(), u32::try_from(self.private[2]).expect("collection ABI range")).unwrap()
    }
    pub(super) fn read(bytes: &[u8]) -> Result<Self, Refusal> {
        let mut w = [0; 8];
        let mut rows = [0; 32];
        if !k::col_checkpoint_read(bytes, &mut w, &mut rows).unwrap() {
            return Err(Refusal::DamagedStore);
        }
        Ok(Self::unpack(w, rows))
    }
    pub(super) fn write(self) -> Vec<u8> {
        let mut dst = vec![0; SPACES_BYTES];
        let n = k::col_checkpoint_write(&self.words(), &self.rows, &mut dst).unwrap();
        assert_ne!(n, 0);
        dst.truncate(n as usize);
        dst
    }
    pub(super) fn start(
        &mut self,
        previous: Option<Self>,
        acknowledged: bool,
    ) -> Result<Load, Refusal> {
        let mut w = self.words();
        let prior = previous.map(|c| c.words());
        let code = k::col_start(
            &mut w,
            &mut self.rows,
            prior.as_ref().map_or(&[][..], |v| v.as_slice()),
            previous.as_ref().map_or(&[][..], |c| &c.rows),
            acknowledged,
        )
        .unwrap();
        *self = Self::unpack(w, self.rows);
        match code {
            1 => Ok(Load::First),
            2 => Ok(Load::Reload {
                retired: [w[6], w[7]].map(|x| u32::try_from(x).ok()),
            }),
            3 => Ok(Load::Retry),
            4 => Err(Refusal::StatePrecondition),
            5 => Err(Refusal::Exhausted),
            _ => unreachable!(),
        }
    }
    pub(super) fn take_rank(&mut self) -> Result<u64, Refusal> {
        let rank = self.private[0];
        self.private[0] = u32::try_from(k::col_rank(u32::try_from(rank).map_err(|_| Refusal::Exhausted)?).unwrap())
            .map_err(|_| Refusal::Exhausted)?
            .into();
        Ok(rank)
    }
}
fn wire(rows: &[Row]) -> Result<Vec<u8>, Refusal> {
    let mut bytes = Vec::new();
    for row in rows {
        row.write(&mut bytes).map_err(|_| Refusal::WrongShape)?;
    }
    Ok(bytes)
}
pub(super) fn digest(rows: &[Row]) -> Result<[u8; 32], Refusal> {
    let mut dst = [0; 32];
    assert!(k::col_digest(&wire(rows)?, &mut dst).unwrap());
    Ok(dst)
}
pub(super) fn declaration(c: &Collection<'_>) -> [u8; 32] {
    let holding = match c.holding {
        Holding::Resident => 0,
        Holding::Windowed => 1,
        Holding::Scoped => 2,
    };
    let fields: Vec<_> = c
        .fields
        .iter()
        .flat_map(|f| {
            let tag = match f.scalar {
                Scalar::Unsigned => 0,
                Scalar::Signed => 1,
                Scalar::Number => 2,
                Scalar::Boolean => 3,
                Scalar::Text => 4,
                Scalar::Bytes => 5,
            };
            [f.number, tag, f.nullable.into(), f.apart.is_some().into()]
        })
        .collect();
    let order: Vec<_> = c
        .order
        .iter()
        .flat_map(|o| [o.field, o.descending.into()])
        .collect();
    let mut dst = [0; 32];
    assert!(
        k::col_declaration(c.shape, c.version, holding, &fields, c.primary, &order, &mut dst)
            .unwrap()
    );
    dst
}
