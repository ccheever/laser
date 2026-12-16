"""Join test harness source locations to the generated binding return trace."""
from pathlib import Path
import os, re, json, subprocess, collections
work=Path(os.environ['W'])
log=(work/'all.log').read_text()
hits=collections.defaultdict(set)
for name,method in re.findall(r'KPOST (\S+) (\w+)',log):
    hits[name].add(method)
cases={}
per_file=collections.defaultdict(list)
for executable in re.findall(r'^\s*Running .*? \((.+)\)$',log,re.M):
    env=dict(os.environ,RUSTC_BOOTSTRAP='1')
    output=subprocess.check_output([executable,'--list','-Z','unstable-options','--format','json'],text=True,env=env)
    for line in output.splitlines():
        info=json.loads(line)
        if info['type']!='test': continue
        name=info['name']
        assert name not in cases,name
        file=info['source_path']
        cases[name]=dict(source=file,ignored_by_default=info['ignore'],calls=sorted(hits[name]))
        per_file[file].append(name)
summary={}
for file,names in sorted(per_file.items()):
    missing=sorted(n for n in names if not hits[n])
    summary[file]=dict(cases=len(names),with_k=len(names)-len(missing),unobserved=missing)
assert len(cases)==sum(map(int,re.findall(r'test result: ok\. (\d+) passed;',log)))
assert any(c['calls'] and c['source'].startswith('sky/') for c in cases.values())
assert any(c['calls'] and c['source'].startswith('post/') for c in cases.values())
(work/'trace.json').write_text(json.dumps(summary,indent=2)+'\n')
rows=[json.dumps(name)+': '+json.dumps(cases[name],sort_keys=True) for name in sorted(cases)]
Path('oracle/cases.json').write_text('{\n  '+',\n  '.join(rows)+'\n}\n')
