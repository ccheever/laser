"""Join local K and the needed definitions from unchanged vendor snapshots."""
from pathlib import Path
from collections import Counter
import re, sys

dst = Path(sys.argv[1])
prefix = 'pt' if Path('api.lsrk').is_file() else 'dg'
local = '\n'.join(p.read_text() for p in sorted(Path('.').glob('*.lsrk')))
# Only include reachable declarations. The shared UTF-8 module also holds
# unrelated Unicode case tables. Keep their large constants out of Pilot.
definitions = {}
names = r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)'
for path in sorted([*Path('vendor').rglob('*.lsrk'), *Path('shared-toml').glob('*.lsrk')]):
    k = re.sub(r'^(?:@export_abi|from .*?)\n', '', path.read_text(), flags=re.M)
    k = re.sub(r'^( +)', lambda m: '\t'*(len(m[1])//2), k, flags=re.M)
    starts = list(re.finditer(names,k,re.M))
    for i, m in enumerate(starts):
        assert m[1] not in definitions, m[1]
        end = starts[i+1].start() if i+1<len(starts) else len(k)
        definitions[m[1]] = k[m.start():end].replace('pub record ', 'record ')
pending = set(re.findall(r'\w+', local)) & definitions.keys()
used = set()
while pending:
    n = pending.pop()
    used.add(n)
    pending |= (set(re.findall(r'\w+',definitions[n])) & definitions.keys()) - used
src = ''.join(v+'\n' for k,v in definitions.items() if k in used)+local+'\n'
(dst/'port.lsrk').write_text(src)
src += Path('oracle/replay.lsrk').read_text()
for path in sorted(Path('oracle/private').glob('*.lsrk')):
    src += '\n' + path.read_text()
for i,call in enumerate(Path('oracle/vectors').read_text().splitlines()):
    src+=f'\npub fn test_{prefix}_vector_{i:03}() -> bool:\n\tfacets no_gc, fuel\n\treturn {call}\n'
duplicates = [n for n,c in Counter(re.findall(names,src,re.M)).items() if c>1]
assert not duplicates, duplicates
(dst/'replay.lsrk').write_text(src)

# The native test runner supplies a larger stack. For default-stack Wasm,
# lend the three large scratch slices from the test host instead. Keep
# the same test bodies and calls, including failure branches.
scratch = 'edit scratch_t: Slice[u64], edit scratch_b: Slice[u8], edit scratch_dst: Slice[u8]'
args = 'edit scratch_t:, edit scratch_b:, edit scratch_dst:, '
helper = re.compile(r'\b(dg_replay|dg_deep|dg_runtime_sources|dg_refusal)\(')
def lend(m):
    body = m[0]
    if not helper.search(body):
        return body
    if body.startswith('pub fn test_'):
        body = body.replace('pub fn test_', '@export_abi\npub fn host_', 1)
        body = body.replace('() -> bool:', '(' + scratch + ') -> bool:', 1)
        return helper.sub(r'\1(' + args, body)
    body = helper.sub(r'\1(' + scratch + ', ', body, count=1)
    for local, param in [('nodes', 'scratch_t'), ('pool', 'scratch_b'), ('result', 'scratch_dst'), ('dst', 'scratch_dst')]:
        decl = re.search(r'^\tvar '+local+r': FixedArray\[u\d+,(\d+)\]=fixed_new\(\)\n', body, re.M)
        if decl:
            body = body.replace(decl[0], '')
            body = body.replace(local+'.as_mut_slice()', param)
            body = body.replace(local+'.as_slice()', param)
    return body
wasm = re.sub(r'^(?:pub )?fn \w+[^\n]*\n(?:\t[^\n]*\n|\n)*', lend, src, flags=re.M)
(dst/'wasm_replay.lsrk').write_text(wasm)
