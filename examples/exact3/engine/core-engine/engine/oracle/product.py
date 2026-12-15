"""Compare the constructor loan with the pinned viewport conversion."""
import json
from pathlib import Path
import struct
from sides import literal
from stack import driver

base = Path('viewport/oracle')


def compare(c):
    code = (c.rust / 'engine/core-engine/src/viewport.rs').read_text()
    start = code.index('pub(super) fn sample(')
    (c.scratch / 'sample_body.rs').write_text(code[start:code.index('\n}', start) + 2])
    fixture = (base / 'sample.rs').read_text()
    # Select the constructor sample test. The additional string, gap
    # and observation drivers require the independent viewport archive.
    prefix = fixture.index('include!("strings.rs");')
    begin = fixture.index('    let mut inputs=Vec::new();', prefix)
    fixture = fixture[:prefix] + 'fn main(){\n' + fixture[begin:]
    fixture = fixture.replace('abi/viewport.rs', 'abi/lifecycle.rs').replace(
        'ce_sample(w,h,f,', 'ce_product(w,h,f,')
    assert fixture.count('ce_product(') == 1
    marker = '    if std::env::args().len()>1 {'
    assert fixture.count(marker) == 1
    fixture = fixture.replace(marker, '''
    let mut random = 0xc07e125au32;
    for i in 0..1_000_000 {
        random = random.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut v = [390f32.to_bits(), 844f32.to_bits(), 16f32.to_bits()];
        v[i%3] = random;
        assert_eq!(reference(v), replay(v), "index {i} {v:?}");
    }
''' + marker)
    src = c.scratch / 'ce_product.rs'
    src.write_text(fixture)
    assert driver(c, src, ['-O', '-L', c.abi, '-lstatic=lifecycle']) == (base / 'sample.tsv').read_text()


def tests():
    data = bytearray()
    for line in (base / 'sample.tsv').read_text().splitlines():
        v, result = map(json.loads, line.split('\t'))
        data.extend(struct.pack('<7I', *v, *result))
    assert len(data) == 189 * 28
    return Path('engine/oracle/product_test.lsrk').read_text().replace('PRODUCT_ROWS', literal(data))
