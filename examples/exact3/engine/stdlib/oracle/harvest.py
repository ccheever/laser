from pathlib import Path
import re,os
src=(Path(os.environ['RUST_TREE'])/'engine/stdlib/src/tests.rs').read_text()
cases=re.findall(r'#\[test\]\s+fn (\w+)\(',src)
assert len(cases)==9
print(src[src.index('#[test]'):].replace('#[test]',''))
print('fn harvest(){')
for i,case in enumerate(cases):
    print(f'println!("pub fn test_stdlib_fixture_{i}() -> bool:"); {case}(); println!("\\treturn true");')
print('}')

# Stream the pinned arithmetic cases instead of collecting their long numeral
# strings. Preserve the generator, RNG order and canonicalization verbatim.
arith = Path(os.environ['RUST_TREE'])/'semantics/difftest/src'
work = Path(os.environ['K_WORK'])/'stdlib'
text = (arith/'arith.rs').read_text()
start = text.index('    let mut rng = Rng::new(seed);', text.index('pub fn run('))
cases = text[start:text.index('        .collect();', start)]
(work/'rng.rs').write_bytes((arith/'rng.rs').read_bytes())
(work/'arith_cases.rs').write_text(
    'mod rng;\nuse rng::Rng;\n'
    + text[text.index('fn canon('):text.index('/// The runner')]
    + text[text.index('const EDGES:'):text.index('fn module(')]
    + 'fn generated(seed: u64, count: usize) -> impl Iterator<Item=Case> {\n'
    + cases.replace('let cases: Vec<Case> = ', '').replace('.map(|i|', '.map(move |i|')
    + '}\n')
