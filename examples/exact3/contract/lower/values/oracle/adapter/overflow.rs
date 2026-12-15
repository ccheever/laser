use crate::values_stream::Stream;
use contract_syntax::{Attr, Expr};

type Case<'a> = (Option<&'a str>, Option<&'a str>);
pub(crate) struct Overflow<'a>(Vec<Case<'a>>, u32);

impl<'a> Overflow<'a> {
    pub(crate) fn of(attrs: impl IntoIterator<Item = &'a Attr>, y: &'a str) -> Self {
        let data = Stream::new(attrs, y);
        let mut size: usize = 8;
        loop {
            let mut pairs = vec![0; size];
            let mut tmp = vec![0; size];
            let r = cl_ffi::cl_overflow(&data.text, data.end, &data.rows, &mut pairs, &mut tmp)
                .unwrap();
            if r == u64::MAX - 1 {
                size = size
                    .checked_mul(2)
                    .filter(|n| u32::try_from(*n).is_ok())
                    .expect("overflow scratch exceeds u32");
                continue;
            }
            assert_ne!(r, u64::MAX);
            crate::values_ffi::trace("overflow");
            let cases = pairs
                .chunks_exact(2)
                .take(r as u32 as usize)
                .map(|pair| (data.axis(pair[0]), data.axis(pair[1])))
                .collect();
            return Self(cases, (r >> 32) as u32);
        }
    }
    pub(crate) fn may_scroll(&self) -> bool {
        cl_ffi::cl_overflow_may_scroll(self.1).unwrap()
    }
    pub(crate) fn may_scroll_y(&self) -> bool {
        cl_ffi::cl_overflow_may_scroll_y(self.1).unwrap()
    }
    pub(crate) fn scrolls_y(&self) -> Option<bool> {
        match cl_ffi::cl_overflow_scrolls_y(self.1).unwrap() {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }
}
