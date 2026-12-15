// Rust surface for the pinned engine callers. Only K decides index state.
// All coordinates, generations, optional rows and status come from send.
use alloc::rc::Rc;
use core::cell::{OnceCell, RefCell};
use core::ops::Range;

#[allow(unused_imports, dead_code)]
mod native {
    include!(concat!(env!("OUT_DIR"), "/idx.rs"));
}

#[cfg(test)]
pub(crate) mod work {
    use super::native::host::Session;
    use core::cell::RefCell;

    std::thread_local! {
        static OBSERVER: RefCell<Session> = {
            let mut session = Session::new(1).unwrap();
            session.create(0).unwrap();
            RefCell::new(session)
        };
    }

    fn observe(n: u64) -> u64 {
        OBSERVER.with(|owner| {
            let mut msg = super::word(n);
            let result = owner.borrow_mut().send(0, 52, &[], &[], &mut msg).unwrap();
            assert_eq!(result, 0);
            msg[0]
        })
    }

    pub(crate) fn count(n: u64) {
        observe(n);
    }
    pub(crate) fn entries() -> u64 {
        observe(0)
    }
}

pub(crate) const END_SLACK: f64 = 1.0;
const NONE: u64 = u32::MAX as u64;
type Message = [u64; 10];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IndexError {
    InvalidHeight,
    InvalidGeometry,
    DuplicateKey(String),
    UnknownKey(String),
    ExtentOverflow,
    CapacityOverflow,
    GenerationExhausted,
}

impl core::fmt::Display for IndexError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        use core::fmt::Error;
        use native::ffi::cp_index_format_error;
        let (code, key) = match self {
            Self::InvalidHeight => (1, ""),
            Self::InvalidGeometry => (2, ""),
            Self::DuplicateKey(key) => (3, key.as_str()),
            Self::UnknownKey(key) => (4, key.as_str()),
            Self::ExtentOverflow => (5, ""),
            Self::CapacityOverflow => (6, ""),
            Self::GenerationExhausted => (7, ""),
        };
        let write = |dst: &mut [u8]| {
            let count = cp_index_format_error(code, key.as_bytes(), dst).map_err(|_| Error)?;
            usize::try_from(count).map_err(|_| Error)
        };
        let mut local = [0; 96];
        let n = write(&mut local)?;
        if n == 0 {
            return Err(Error);
        }
        let mut extended;
        let bytes = if n > local.len() {
            extended = vec![0; n];
            if write(&mut extended)? != n {
                return Err(Error);
            }
            extended.as_slice()
        } else {
            &local[..n]
        };
        f.write_str(core::str::from_utf8(bytes).map_err(|_| Error)?)
    }
}

impl core::error::Error for IndexError {}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MeasurementToken {
    epoch: u64,
    generation: u64,
}

#[derive(Clone, Debug)]
pub struct Anchor(Message);

#[derive(Clone, PartialEq, Debug)]
pub struct Window {
    pub(crate) offset: f64,
    pub visible: Range<usize>,
    pub overscan: Range<usize>,
    pub segments: Vec<Range<usize>>,
}

pub struct SizeIndex {
    owner: RefCell<native::host::Session>,
    // The Rust &str returned by key must stay valid through other reads.
    keys: OnceCell<Rc<[Rc<str>]>>,
}

fn position(i: u64) -> Option<usize> {
    (i != NONE).then_some(i as usize)
}
fn range(bits: u64) -> Range<usize> {
    (bits >> 32) as usize..bits as u32 as usize
}
fn number(i: usize) -> u64 {
    u32::try_from(i).unwrap_or(u32::MAX).into()
}
fn word(x: u64) -> Message {
    let mut m = [0; 10];
    m[0] = x;
    m
}

impl SizeIndex {
    fn send(
        &self,
        op: u32,
        key: &[u8],
        ends: &[u32],
        mut m: Message,
    ) -> Result<Message, IndexError> {
        self.exchange(op, key, ends, &mut m)?;
        Ok(m)
    }

    fn exchange(
        &self,
        op: u32,
        key: &[u8],
        ends: &[u32],
        m: &mut Message,
    ) -> Result<(), IndexError> {
        use IndexError::*;
        let result = self
            .owner
            .borrow_mut()
            .send(0, op, key, ends, m)
            .expect("K index trapped");
        #[cfg(test)]
        work::count(m[9]);
        match result {
            0 => Ok(()),
            1 => Err(InvalidHeight),
            2 => Err(InvalidGeometry),
            3 => {
                let key = if ends.is_empty() {
                    key
                } else {
                    let stride = if op == 9 { 2 } else { 1 };
                    let at = m[8] as usize * stride;
                    let first = if at == 0 { 0 } else { ends[at - stride] };
                    &key[first as usize..ends[at] as usize]
                };
                Err(DuplicateKey(std::str::from_utf8(key).unwrap().to_owned()))
            }
            4 => Err(UnknownKey(std::str::from_utf8(key).unwrap().to_owned())),
            5 => Err(ExtentOverflow),
            6 => Err(CapacityOverflow),
            7 => Err(GenerationExhausted),
            _ => panic!("malformed index message {op}"),
        }
    }

    fn call(&self, op: u32, arg: u64) -> Message {
        self.send(op, &[], &[], word(arg)).unwrap()
    }

    pub fn new(estimate: f64) -> Result<Self, IndexError> {
        let mut session =
            native::host::Session::new(1).map_err(|_| IndexError::CapacityOverflow)?;
        session.create(0).expect("new K index");
        let index = Self {
            owner: RefCell::new(session),
            keys: OnceCell::new(),
        };
        index.send(0, &[], &[], word(estimate.to_bits()))?;
        Ok(index)
    }

    pub fn arm(&mut self) {
        self.call(1, 0);
    }
    pub fn disarm(&mut self) {
        self.call(2, 0);
    }
    pub fn rollback(&mut self) {
        self.keys.take();
        self.call(3, 0);
    }

    pub fn replace_keys(
        &mut self,
        keys: Vec<Rc<str>>,
        anchor: Option<&mut Anchor>,
    ) -> Result<(), IndexError> {
        let mut bytes = vec![];
        let mut ends = Vec::with_capacity(keys.len());
        for key in keys {
            bytes.extend_from_slice(key.as_bytes());
            ends.push(
                bytes
                    .len()
                    .try_into()
                    .map_err(|_| IndexError::CapacityOverflow)?,
            );
        }
        let mut m = anchor.as_ref().map_or_else(|| word(NONE), |a| a.0);
        let result = self.exchange(4, &bytes, &ends, &mut m);
        // Retargeting precedes the extent check. A rejected rebuild can
        // change the caller's anchor while leaving membership untouched.
        if let Some(a) = anchor {
            a.0[..6].copy_from_slice(&m[..6]);
        }
        result?;
        self.keys.take();
        Ok(())
    }
    pub(crate) fn splice_keys(
        &mut self,
        start: usize,
        end: usize,
        middle: Vec<(Rc<str>, Option<usize>)>,
    ) -> Result<(), IndexError> {
        let mut bytes = vec![];
        let mut moves = Vec::new();
        for (key, old) in middle {
            bytes.extend_from_slice(key.as_bytes());
            let end = u32::try_from(bytes.len()).map_err(|_| IndexError::CapacityOverflow)?;
            moves.extend([end, old.map_or(u32::MAX, |i| number(i) as u32)]);
        }
        let mut msg = word(start as u64);
        msg[1] = end as u64;
        self.send(9, &bytes, &moves, msg)?;
        self.keys.take();
        Ok(())
    }

    #[cfg(not(exact_core_no_std))]
    pub(crate) fn replace_keys_indexed(
        &mut self,
        keys: Vec<Rc<str>>,
        positions: std::collections::HashMap<Rc<str>, usize>,
    ) -> Result<(), IndexError> {
        debug_assert_eq!(positions.len(), keys.len());
        let mut bytes = vec![];
        let mut pairs = Vec::new();
        for (key, position) in positions {
            bytes.extend_from_slice(key.as_bytes());
            let end = u32::try_from(bytes.len()).map_err(|_| IndexError::CapacityOverflow)?;
            pairs.extend([end, number(position) as u32]);
        }
        self.send(42, &bytes, &pairs, word(0))?;
        self.keys.take();
        Ok(())
    }

    pub(crate) fn resize(
        &mut self,
        estimate: f64,
        gap: f64,
        kept: &[usize],
    ) -> Result<(), IndexError> {
        let mut msg = word(estimate.to_bits());
        msg[1] = gap.to_bits();
        let indices = kept.iter().map(|&i| number(i) as u32).collect::<Vec<_>>();
        self.send(26, &[], &indices, msg).map(drop)
    }

    pub fn push_back(&mut self, key: Rc<str>) -> Result<(), IndexError> {
        self.send(5, key.as_bytes(), &[], word(0))?;
        self.keys.take();
        Ok(())
    }
    pub fn push_front(&mut self, key: Rc<str>) -> Result<(), IndexError> {
        self.send(6, key.as_bytes(), &[], word(0))?;
        self.keys.take();
        Ok(())
    }
    pub fn pop_back(&mut self) -> Result<bool, IndexError> {
        self.keys.take();
        Ok(self.send(7, &[], &[], word(0))?[0] != 0)
    }
    pub fn pop_front(&mut self) -> Result<bool, IndexError> {
        self.keys.take();
        Ok(self.send(8, &[], &[], word(0))?[0] != 0)
    }
    pub fn len(&self) -> usize {
        self.call(10, 0)[0] as usize
    }
    pub fn position(&self, key: &str) -> Option<usize> {
        position(self.send(11, key.as_bytes(), &[], word(0)).unwrap()[0])
    }
    fn key_snapshot(&self) -> &Rc<[Rc<str>]> {
        self.keys.get_or_init(|| {
            let size = self.call(36, 0);
            let mut data = vec![0; size[0] as usize];
            let mut ends = vec![0; size[1] as usize];
            assert!(
                self.owner
                    .borrow_mut()
                    .order(0, &mut data, &mut ends)
                    .unwrap()
            );
            let mut start = 0;
            ends.into_iter()
                .map(|end| {
                    let key = Rc::from(std::str::from_utf8(&data[start..end as usize]).unwrap());
                    start = end as usize;
                    key
                })
                .collect()
        })
    }
    pub(crate) fn order(&self) -> Rc<[Rc<str>]> {
        Rc::clone(self.key_snapshot())
    }
    pub(crate) fn shared_key(&self, i: usize) -> Option<&Rc<str>> {
        (self.call(48, number(i))[0] != 0).then(|| &self.key_snapshot()[i])
    }
    pub fn key(&self, i: usize) -> Option<&str> {
        self.shared_key(i).map(Rc::as_ref)
    }
    pub fn height(&self, i: usize) -> Option<f64> {
        let m = self.call(12, number(i));
        (m[0] != 0).then(|| f64::from_bits(m[1]))
    }
    pub fn measurement_token_at(&self, i: usize) -> Option<MeasurementToken> {
        let m = self.call(12, number(i));
        (m[0] != 0).then_some(MeasurementToken {
            epoch: m[2],
            generation: m[3],
        })
    }
    pub fn is_measured_at(&self, i: usize) -> bool {
        self.call(12, number(i))[7] != 0
    }
    pub fn prefix(&self, end: usize) -> Option<f64> {
        let m = self.call(13, number(end));
        (m[0] != 0).then(|| f64::from_bits(m[1]))
    }
    pub fn total_height(&self) -> f64 {
        f64::from_bits(self.call(14, 0)[0])
    }
    pub(crate) fn item_gap(&self) -> f64 {
        f64::from_bits(self.call(47, 0)[2])
    }
    pub fn leading(&self) -> f64 {
        f64::from_bits(self.call(47, 0)[0])
    }
    pub fn trailing(&self) -> f64 {
        f64::from_bits(self.call(47, 0)[1])
    }
    pub fn scroll_extent(&self) -> f64 {
        f64::from_bits(self.call(14, 0)[3])
    }
    pub fn range_measured(&self, r: Range<usize>) -> bool {
        let mut m = word(number(r.start));
        m[1] = number(r.end);
        self.send(15, &[], &[], m).unwrap()[0] != 0
    }
    pub fn row_at(&self, offset: f64) -> Result<Option<usize>, IndexError> {
        Ok(position(
            self.send(16, &[], &[], word(offset.to_bits()))?[0],
        ))
    }
    pub fn max_offset(&self, viewport: f64) -> f64 {
        f64::from_bits(self.call(17, viewport.to_bits())[0])
    }
    pub(crate) fn measurement_token(&self, key: &str) -> Option<MeasurementToken> {
        let m = self.send(28, key.as_bytes(), &[], word(0)).unwrap();
        (m[0] != 0).then_some(MeasurementToken {
            epoch: m[1],
            generation: m[2],
        })
    }
    pub(crate) fn is_measured(&self, key: &str) -> bool {
        self.send(28, key.as_bytes(), &[], word(0)).unwrap()[3] != 0
    }
    pub(crate) fn set_measured_height(
        &mut self,
        key: &str,
        token: MeasurementToken,
        height: f64,
    ) -> Result<bool, IndexError> {
        let mut m = word(0);
        m[1] = token.epoch;
        m[2] = token.generation;
        m[3] = height.to_bits();
        Ok(self.send(29, key.as_bytes(), &[], m)?[0] != 0)
    }
    pub(crate) fn padded_extent_definitely_fits(&self, maximum: f64) -> bool {
        self.call(19, maximum.to_bits())[0] != 0
    }
    pub(crate) fn spread_estimates(
        &mut self,
        range: Range<usize>,
        delta: f64,
    ) -> Result<(), IndexError> {
        let mut m = word(number(range.start));
        m[1] = number(range.end);
        m[2] = delta.to_bits();
        self.send(25, &[], &[], m).map(drop)
    }
    pub(crate) fn noise_at(&self, i: usize, size: f64) -> bool {
        let mut m = word(number(i));
        m[1] = size.to_bits();
        self.send(18, &[], &[], m).unwrap()[0] != 0
    }
    pub(crate) fn denoised(&self, i: usize, size: f64) -> f64 {
        let mut m = word(number(i));
        m[1] = size.to_bits();
        f64::from_bits(self.send(49, &[], &[], m).unwrap()[1])
    }
    pub fn set_measured_height_at(
        &mut self,
        i: usize,
        token: MeasurementToken,
        height: f64,
    ) -> Result<bool, IndexError> {
        let mut m = word(number(i));
        m[1] = token.epoch;
        m[2] = token.generation;
        m[3] = height.to_bits();
        Ok(self.send(20, &[], &[], m)?[0] != 0)
    }
    pub fn invalidate_all(&mut self) -> Result<(), IndexError> {
        self.send(21, &[], &[], word(0)).map(drop)
    }
    pub fn invalidate_row(&mut self, key: &str) -> Result<MeasurementToken, IndexError> {
        let m = self.send(22, key.as_bytes(), &[], word(0))?;
        Ok(MeasurementToken {
            epoch: m[0],
            generation: m[1],
        })
    }
    pub fn set_leading(&mut self, extent: f64) {
        self.call(23, extent.to_bits());
    }
    pub fn set_trailing(&mut self, extent: f64) {
        self.call(24, extent.to_bits());
    }
    pub fn capture_anchor(
        &self,
        raw: f64,
        viewport: f64,
        follow: bool,
    ) -> Result<Anchor, IndexError> {
        let mut m = word(raw.to_bits());
        m[1] = viewport.to_bits();
        m[2] = follow.into();
        self.send(30, &[], &[], m).map(Anchor)
    }
    pub fn follows_end(anchor: &Anchor) -> bool {
        anchor.0[3] != 0
    }
    fn resolve(anchor: &Anchor, viewport: f64, f: impl FnOnce(usize) -> Option<usize>) -> u64 {
        if !native::ffi::cp_index_resolve_row(anchor.0[0], Self::follows_end(anchor), viewport)
            .unwrap()
        {
            return NONE;
        }
        position(anchor.0[0]).and_then(f).map_or(NONE, number)
    }
    pub fn retarget_anchor(&self, anchor: &mut Anchor, f: impl FnOnce(usize) -> Option<usize>) {
        let mut m = anchor.0;
        m[6] = Self::resolve(anchor, 0., f);
        anchor.0 = self.send(31, &[], &[], m).unwrap();
    }
    pub fn restore_anchor(
        &self,
        anchor: &Anchor,
        viewport: f64,
        f: impl FnOnce(usize) -> Option<usize>,
    ) -> Result<(f64, f64), IndexError> {
        let mut m = anchor.0;
        m[6] = viewport.to_bits();
        m[7] = Self::resolve(anchor, viewport, f);
        let answer = self.send(32, &[], &[], m)?;
        Ok((f64::from_bits(answer[0]), f64::from_bits(answer[1])))
    }
    pub fn window(
        &self,
        offset: f64,
        viewport: f64,
        pins: [Option<&str>; 2],
    ) -> Result<Window, IndexError> {
        self.window_led(offset, viewport, [viewport; 2], pins)
    }
    pub fn window_led(
        &self,
        offset: f64,
        viewport: f64,
        lead: [f64; 2],
        pins: [Option<&str>; 2],
    ) -> Result<Window, IndexError> {
        let mut m = word(offset.to_bits());
        m[1] = viewport.to_bits();
        m[2] = lead[0].to_bits();
        m[3] = lead[1].to_bits();
        m[4] = pins[0].is_some().into();
        m[5] = pins[1].is_some().into();
        let [first, second] = pins.map(|k| k.unwrap_or_default().as_bytes());
        let status = self
            .owner
            .borrow_mut()
            .window(0, first, second, &mut m)
            .unwrap();
        #[cfg(test)]
        work::count(m[9]);
        match status {
            0 => (),
            2 => return Err(IndexError::InvalidGeometry),
            6 => return Err(IndexError::CapacityOverflow),
            _ => panic!("malformed window request"),
        }
        let answer = m;
        Ok(Window {
            offset: f64::from_bits(answer[0]),
            visible: range(answer[1]),
            overscan: range(answer[2]),
            segments: (0..answer[3]).map(|i| range(self.call(34, i)[0])).collect(),
        })
    }

    #[cfg(test)]
    pub(crate) fn fingerprint(&self) -> String {
        #[derive(Debug)]
        #[allow(dead_code)]
        struct RowHeight {
            height: f64,
            generation: u64,
            measured_epoch: Option<u64>,
        }

        struct Ordered<'a>(&'a [Rc<str>], &'a [u64]);
        impl core::fmt::Debug for Ordered<'_> {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.debug_map().entries(self.1.iter().map(|&i| (&self.0[i as usize], i))).finish()
            }
        }

        let keys = self.key_snapshot();
        let mut owner = self.owner.borrow_mut();
        let required = owner.fingerprint(0, &mut []).unwrap();
        let mut words = vec![0; usize::try_from(required).unwrap()];
        assert_eq!(owner.fingerprint(0, &mut words).unwrap(), required);
        work::count(*words.last().unwrap());
        let n = words[0] as usize;
        assert_eq!(n, keys.len());
        let positions = Ordered(keys, &words[3..3 + n]);
        let rows: Vec<_> = words[3 + n..3 + 4 * n].chunks_exact(3)
            .map(|w| RowHeight {
                height: f64::from_bits(w[0]),
                generation: w[1],
                measured_epoch: (w[2] != 0).then_some(w[2]),
            }).collect();
        let tree = &words[3 + 4 * n..words.len() - 1];
        let (bits, measured) = tree.split_at(tree.len() / 2);
        let sums: Vec<_> = bits.iter().copied().map(f64::from_bits).collect();
        format!("{keys:?} {positions:?} {rows:?} {} {} Entries({sums:?}) Entries({measured:?})",
                words[1], words[2])
    }
}

// A borrow keeps the source alive and read-only. K owns all changed
// nodes and validates the handle on each call.
pub(crate) struct HeightPreview<'a> {
    index: &'a SizeIndex,
    handle: u64,
}

impl SizeIndex {
    pub(crate) fn preview_heights(&self) -> HeightPreview<'_> {
        HeightPreview {
            index: self,
            handle: self.call(43, 0)[0],
        }
    }
}

impl HeightPreview<'_> {
    pub(crate) fn set_height(&mut self, position: usize, height: f64) {
        let mut msg = word(self.handle);
        msg[1] = number(position);
        msg[2] = height.to_bits();
        self.index.send(44, &[], &[], msg).unwrap();
    }

    pub fn total_height(&self) -> f64 {
        f64::from_bits(self.index.call(45, self.handle)[0])
    }
}

impl Drop for HeightPreview<'_> {
    fn drop(&mut self) {
        let result = self
            .index
            .owner
            .borrow_mut()
            .send(0, 46, &[], &[], &mut word(self.handle));
        if !std::thread::panicking() {
            assert_eq!(result.expect("K preview release trapped"), 0);
        }
    }
}
