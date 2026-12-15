"""Assemble standalone K. Copy declarations only, in dependency order."""
import os
from pathlib import Path
import sys
import re

root = Path(__file__).resolve().parents[1]
dest = Path(sys.argv[1])
# Only fault.py passes a source directory. Always load every local module
# there, including the module modified by kmutate. Never fall back per file.
local = Path(sys.argv[3]).resolve() if len(sys.argv)==4 else root
only = os.environ.get('AST_ONLY')
files = ['vendor/base/'+name for name in ['text','radix','ascii','codec','cursor','digest','fields','pull','ignore','json','number']]
files += ['vendor/plan/kernel-helpers/schema','vendor/plan/semantics/paths']
files += ['vendor/kernel/schema/'+n for n in ['types','common','symbols']]
files += ['vendor/plan/kernel-helpers/bridge']
files += [str(p.relative_to(root).with_suffix('')) for p in sorted((root/'vendor/vector').rglob('*.lsrk'))]
files += ['vendor/engine/core-plan/native/nodes','vendor/engine/core-plan/native/presentation']
files += ['vendor/toolchain/api/'+n for n in ['types','json','writer','release']]
files += [str(p.relative_to(root).with_suffix('')) for p in sorted((root/'vendor/modules/schema').glob('*.lsrk'))]
files += ['vendor/engine/core-plan/display/common','vendor/engine/core-link/native','vendor/engine/core-link/fonts']
files += ['types','unicode','lib','manifest_impact','gesture','host_manifest','plist','info','privacy','classify','build','fs_confined','publication','stamp','vectors']
decls = {}
selected = set()
if len(sys.argv)>2:
    files.append('oracle/probes')
    groups = {}
    for line in Path(sys.argv[2]).read_text().splitlines():
        group,check = line.split('\t')
        if not only or group == only:
            groups.setdefault(group,[]).append(check)
            selected.update(re.findall(r'\bast_\w+',check))
    assert groups or only
for file in files:
    folder=root if '/' in file else local
    src=(folder/(file+'.lsrk')).read_text().expandtabs(2)
    # Imports are resolved by inclusion here. Restrict large base ROMs to
    # the definitions reachable from the stamp library or selected probes.
    starts=list(re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:const|record|sum|fn) (\w+)', src, re.M))
    for i,m in enumerate(starts):
        name=m[1]
        assert name not in decls, name
        decls[name]=src[m.start():starts[i+1].start() if i+1<len(starts) else len(src)]
        if name.startswith('test_ast_') and (not only or name.startswith('test_ast_'+only)):
            selected.add(name)
        if not only and not file.startswith(('vendor/','oracle/')):
            selected.add(name)
pending=list(selected)
while pending:
    name=pending.pop()
    if name not in decls: continue
    called=set(re.findall(r'\b\w+\b',decls[name].split('// @ref')[0]))
    fresh=(called & decls.keys())-selected
    pending.extend(fresh)
    selected.update(fresh)
with dest.open('w') as output:
    for name,src in decls.items():
        if name in selected: print(src,file=output)
    if len(sys.argv)>2:
        for group, checks in groups.items():
            for i in range(0,len(checks),12):
                print(f'@export_abi\npub fn test_ast_{group}_{i}() -> bool:\n  facets fuel',file=output)
                for check in checks[i:i+12]:
                    print(f'  if not ({check}): return false',file=output)
                print('  return true', file=output)
