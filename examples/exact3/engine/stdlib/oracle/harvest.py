from pathlib import Path
import re,os
src=(Path(os.environ['LANE_ROOT'])/'rust/engine/stdlib/src/tests.rs').read_text()
cases=re.findall(r'#\[test\]\s+fn (\w+)\(',src)
assert len(cases)==9
print(src[src.index('#[test]'):].replace('#[test]',''))
print('fn harvest(){')
for i,case in enumerate(cases):
    print(f'println!("pub fn test_stdlib_fixture_{i}() -> bool:"); {case}(); println!("\\treturn true");')
print('}')
