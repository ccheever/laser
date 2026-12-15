"""Replay the unmodified Rust fixtures, inserting comparisons at the oracle calls."""
import os
from pathlib import Path

root = Path(os.environ['LANE_ROOT'])
src = root/'rust/js/value/tests/it'
out = root/'scratch'
j = (src/'json.rs').read_text()
rng = j[j.index('struct Rng'):j.index('/// A number token')]
numbers = j[j.index('fn numbers_are_written'):j.index('/// Inline and shared')]
numbers = numbers.replace('assert_eq!(Json::Number', '''
        let (tag, bits) = match *n {
            Number::PosInt(x) => (6, x),
            Number::NegInt(x) => (7, x as u64),
            Number::Float(x) => (2, x.to_bits()),
        };
        let mut buf = [0u8; 512];
        let count = k::jv_number(tag, bits, &mut buf).unwrap();
        assert_eq!(std::str::from_utf8(&buf[..count as usize]).unwrap(), reference(n), "{n:?}");
        assert_eq!(Json::Number''')
(out/'numbers.rs').write_text(rng + numbers)
