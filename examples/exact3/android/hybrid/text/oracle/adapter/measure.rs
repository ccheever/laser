use crate::{
    ah_k as k,
    ah_text_marshal::{bits, from_bits, rows},
};
impl AndroidMeasure for FixedMeasure {
    fn measure(&self, text: &str, size: f32, _: u16, line: f32, _: bool, width: f32) -> Metrics {
        let mut out = [0; 3];
        assert!(k::ah_measure_fixed(
            text.as_bytes(),
            size.to_bits(),
            line.to_bits(),
            width.to_bits(),
            cfg!(target_arch = "aarch64"),
            &mut out
        )
        .unwrap());
        from_bits(out)
    }
}
#[derive(Default)]
struct Storage {
    table: Vec<u32>,
    bytes: Vec<u8>,
}
impl Storage {
    fn len(&self) -> usize {
        self.table.get(2).copied().unwrap_or(0) as usize
    }
    fn capacity(&self) -> usize {
        self.table.capacity()
    }
}
pub(crate) struct CachedMeasure<M: AndroidMeasure> {
    inner: M,
    cache: RefCell<Storage>,
    clock: Cell<u32>,
}
impl<M: AndroidMeasure> CachedMeasure<M> {
    pub(crate) fn new(inner: M) -> Self {
        Self {
            inner,
            cache: RefCell::default(),
            clock: Cell::default(),
        }
    }
}
impl<M: AndroidMeasure> StyledPlatform for CachedMeasure<M> {
    fn measure(&self, r: &Measurement<'_>) -> Metrics {
        let (text, styles, offer, width) = rows(r);
        let count = k::ah_measure_runs(
            cfg!(any(feature = "inline-text", not(exact_native))),
            u32::try_from(r.runs.len()).unwrap(),
        )
        .unwrap() as usize;
        let text = &text[..styles[7 * count] as usize];
        let styles = &styles[..7 + 7 * count];
        let mut key = vec![0; 32 + text.len() + 14 * count];
        let mut selected = [0];
        let n =
            k::ah_measure_measure_paragraph(text, styles, offer, width, &mut key, &mut selected)
                .unwrap();
        key.truncate(usize::try_from(n).unwrap());
        // Each call owns its own continuation. Keep no RefCell guard
        // live while calling the platform, which can measure again.
        let mut st = [0; 6];
        let mut output = [0; 3];
        let mut op = k::ah_measure_start(&mut st, selected[0], &key).unwrap();
        loop {
            let (response, used) = match op {
                1 => {
                    let Storage { table, bytes } = &mut *self.cache.borrow_mut();
                    table.resize(40964, 0);
                    table[0] = self.clock.get();
                    let status = k::ah_measure_lookup(table, bytes, &key, &mut output).unwrap();
                    self.clock.set(table[0]);
                    (status, 0)
                }
                2 => {
                    let style = match st[1] {
                        0 => r.paragraph.strut,
                        n => r.runs[n as usize - 1].style,
                    };
                    output = bits(self.inner.measure_paragraph(
                        std::str::from_utf8(text).unwrap(),
                        style,
                        &key[st[3] as usize..],
                        f32::from_bits(st[2]),
                    ));
                    (1, self.cache.borrow().table[3])
                }
                3 => {
                    let Storage { table, bytes } = &mut *self.cache.borrow_mut();
                    bytes.resize(st[5] as usize, 0);
                    (
                        k::ah_measure_insert(table, bytes, &key, &output).unwrap(),
                        0,
                    )
                }
                4 => return from_bits(output),
                _ => unreachable!(),
            };
            op = k::ah_measure_continue(&mut st, op, response, used).unwrap();
        }
    }
}
