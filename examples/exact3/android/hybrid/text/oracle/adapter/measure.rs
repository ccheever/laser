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
        let mut key = vec![0; 32 + text.len() + 14 * r.runs.len()];
        let mut selected = [0];
        let n =
            k::ah_measure_measure_paragraph(&text, &styles, offer, width, &mut key, &mut selected)
                .unwrap();
        key.truncate(usize::try_from(n).unwrap());
        {
            let Storage { table, bytes } = &mut *self.cache.borrow_mut();
            table.resize(40964, 0);
            table[0] = self.clock.get();
            let mut out = [0; 3];
            let hit = k::ah_measure_lookup(table, bytes, &key, &mut out).unwrap();
            self.clock.set(table[0]);
            match hit {
                1 => return from_bits(out),
                0 => {}
                _ => unreachable!(),
            }
        }
        let style = match selected[0] {
            0 => r.paragraph.strut,
            n => r.runs[n as usize - 1].style,
        };
        let width = f32::from_le_bytes(key[24..28].try_into().unwrap());
        let metrics = self.inner.measure_paragraph(
            std::str::from_utf8(&text).unwrap(),
            style,
            &key[32 + text.len()..],
            width,
        );
        let Storage { table, bytes } = &mut *self.cache.borrow_mut();
        bytes.resize(table[3] as usize + key.len(), 0);
        assert_eq!(
            k::ah_measure_insert(table, bytes, &key, &bits(metrics)).unwrap(),
            1
        );
        metrics
    }
}
