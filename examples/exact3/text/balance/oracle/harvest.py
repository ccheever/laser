from pathlib import Path
import re
s = Path('text/balance/src/lib.rs').read_text().split('#[cfg(test)]')[1]
names = re.findall(r'#\[test\]\s+fn (\w+)\(', s)
assert len(names) == 3
s = s.replace('#[test]', '').rstrip()[:-1]
Path('src/cases.rs').write_text(s+'pub fn run(){' + ''.join(n+'();' for n in names)+'}}')
src=Path('text/balance/src/lib.rs').read_text().split('#[cfg(test)]')[0]
src=src[src.index('extern crate alloc;'):]
Path('src/private.rs').write_text(src.replace('    previous: Vec<f64>', '    pub previous: Vec<f64>').replace('    current: Vec<f64>','    pub current: Vec<f64>'))
