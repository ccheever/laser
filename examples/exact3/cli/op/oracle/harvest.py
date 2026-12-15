import re,os
from pathlib import Path
tests=(Path(os.environ['LANE_ROOT'])/'rust/cli/op/src/lib.rs').read_text().split('use super::*;')[1].rsplit('}',1)[0]
cases=re.findall(r'#\[test\]\s+fn (\w+)',tests)
assert len(cases)==4
print(tests.replace('#[test]','').replace('Verdict::of(', 'record_verdict(').replace('Envelope::new(', 'record_envelope(').replace('Outcome::refused(', 'record_refusal('))
print('fn harvest(){')
for i,c in enumerate(cases):
    print(f'println!("pub fn test_op_fixture_{i}() -> bool:"); {c}(); println!("\\treturn true");')
print('}')
