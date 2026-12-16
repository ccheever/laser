"""A broken range guard may trap, so test these mutants in separate builds."""
from pathlib import Path
import os, re, subprocess

group=Path(os.environ['GROUP'])
src=Path('content.lsrk').read_text()
cases=(group/'oracle/guards.lsrk').read_text()
limits=(group/"oracle/limits.lsrk").read_text()
for name in ['row_bounds','capacity']:
    prefix='pub fn test_gc_content_private_'+name
    cases+=prefix+limits.split(prefix,1)[1].split("pub fn test_gc_content_private_",1)[0]
# These tests exercise private entry guards that can trap in a mutant.
# Use the same declarations as the verified library, without compiling
# every unrelated World and Schema function for each isolated fault.
blocks = {}
pattern = r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum) (\w+).*\n(?:[\t ].*\n|\n|//.*\n)*'
for match in re.finditer(pattern, src, re.M):
    assert match[1] not in blocks
    blocks[match[1]] = match[0]
used = set()
pending = set(re.findall(r'\w+', cases))
while pending:
    name = pending.pop()
    if name in blocks and name not in used:
        used.add(name)
        pending.update(re.findall(r'\w+',blocks[name]))
src = ''.join(block for name,block in blocks.items() if name in used)
guards=['n>src.len or n>dst.len','read.first>bytes.len or read.count>bytes.len-read.first',
        'used>storage.len or count>rows.len/6','count>=rows.len/6','rows[j+4]>0xffffffff']
guards.extend(['next>=(members.len/2)-a', 'members[(a+next)*2+1]>0xffffffff',
               'as_u64(a)+as_u64(b)>as_u64(members.len/2)'])
count=cases.count("pub fn test_")
for i,guard in enumerate([None,*guards]):
    path=Path(f"bounds{i}.lsrk")
    if guard:
        assert src.count(guard)==1
    replacement='next>(members.len/2)-a' if guard=='next>=(members.len/2)-a' else 'false'
    path.write_text((src.replace(guard,replacement) if guard else src)+cases)
    p=subprocess.run([os.environ['LASER'],'test',path],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    path.with_suffix('.log').write_text(p.stdout)
    print(p.stdout[-350:])
    if guard:
        assert p.returncode and ('FAIL' in p.stdout or 'trap' in p.stdout.lower() or 'abort' in p.stdout.lower()), p.stdout[-800:]
    else:
        assert not p.returncode and f'{count}/{count} passed' in p.stdout
Path('bounds.count').write_text(str(count))
