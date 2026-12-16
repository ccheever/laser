from pathlib import Path
import json,os,re,subprocess
s=Path(os.environ['S'])
source=(s/'replay.lsrk').read_text()
seeds=[
    ('if left==0: return GB_INVALID_PLAN','if false: return GB_INVALID_PLAN'),
    ('if layouts>30: return 2','if layouts>=30: return 2'),
    ('if gm_serves(s:, e:, layouts:):','if true:'),
    ('text: b"WGSL override "', 'text: b"WGSL overrides "'),
    ('if events[q]==0: links[i]=j','if events[q]==1: links[i]=j'),
    ('if cmp==0: break\n\t\t\t\tpos-=1','if cmp==2: break\n\t\t\t\tpos-=1'),
    ('n: bytes.len, mode: 2','n: bytes.len, mode: 1'),
    ('text: b"xcrun "', 'text: b"xcruN "'),
    ('if next==0: break\n\t\t\ti+=next','if true: break\n\t\t\ti+=next'),
    ('if value<graph[base]:', 'if value<=graph[base]:'),
    ('if c<97 or c>122: return GM_NONE','if c<96 or c>122: return GM_NONE'),
    ('else if previous==2:', 'else if true:'),
    ('else if op==3:\n\t\tnext=4', 'else if true:\n\t\tnext=4'),
    ('globals[value]=1', 'globals[value]=0'),
    ('if index.len!=g.length or not source.eq_at(g.start,index): continue', 'if false: continue'),
    ('if n==GM_NONE: return GM_SPACE\n\t\treturn as_u64(n)', 'if false: return GM_SPACE\n\t\treturn as_u64(n)'),
    ('text: b"SDKROOT"', 'text: b"BADROOT"'),
    ('v2025.1 ', 'v2025.2 '),
    ('space254);', 'space253);'),
    ('dst[6+i]=512+samplers', 'dst[6+i]=513+samplers'),
    ('if v[9]!=0: return 2', 'if v[9]!=0: return 11'),
    ('if order==0: duplicate=true', 'if order==0: duplicate=false'),
    ('n: text.len, mode: 1', 'n: text.len, mode: 0'),
    ('if op==6: next=5', 'if op==6: next=6'),
    ('b"-mmacosx-version-min=13.0"', 'b"-mmacosx-version-min=14.0"'),
    ('one=fresh\n\t\t\t\t\tinsert=pos\n\t\t\t\tfor i in pos', 'one=uint\n\t\t\t\t\tinsert=pos\n\t\t\t\tfor i in pos'),
    ('one=b\n\t\tlet end=pos+size', 'one=a\n\t\tlet end=pos+size'),
    ('ranges[p]=used-(next-start)', 'ranges[p]=used'),
    ('if job[2]!=0: next=6', 'if job[2]!=0: next=5'),
    ('b"spirv-val rejected the shader: "','b"spirv-val rejected shader: "'),
    ('if mappings!=0: selected+=256','if mappings==0: selected+=256'),
    ('if library and reflected: return 0','if library or reflected: return 0'),
    ('return n<=4294967295-used','return n<4294967295-used'),
    ('jobs[2*i+1]=end-i','jobs[2*i+1]=1'),
    ('nonce+%(as_u64(step-1)*24)','nonce+%(as_u64(step-1)*23)'),
    ('if job[1]<count:\n\t\tjob[0]=11','if job[1]<=count:\n\t\tjob[0]=11'),
    ('if ids[i]==value: return true','if ids[i]!=value: return true'),
    ('if group>=254: return 256','if group>254: return 256'),
    ('if stage==4:\n\t\tif dims[0]', 'if stage==3:\n\t\tif dims[0]'),
]
# Build independent copies of each mutated function and its transitive
# callers in one program. Every mutant needs its own failed test.
defs={m[1]:m[0] for m in re.finditer(
    r'^(?:pub )?fn (\w+)\([^\n]*\n(?:\t[^\n]*\n|\n)*',source+'\n',re.M)}
calls={k:set(re.findall(r'\b(\w+)\(',v)) & defs.keys() for k,v in defs.items()}
production=(s/'bake.lsrk').read_text()
path=s/'seed.lsrk'
with path.open('w') as f:
    print(source,file=f)
    for i,(old,new) in enumerate(seeds):
        assert production.count(old)==1,old
        owner,=[key for key,v in defs.items() if old in v and v in production+"\n"]
        names={owner}
        while more:={k for k,v in calls.items() if v & names}-names:
            names.update(more)
        assert any(k.startswith('test_') for k in names),owner
        for key,body in defs.items():
            if key not in names: continue
            if key==owner: body=body.replace(old,new,1)
            def rename(m):
                name=m[1]
                if name not in names: return name
                return f'test_m{i}_'+name if name.startswith('test_') else f'm{i}_'+name
            print(re.sub(r'\b(\w+)(?=\()',rename,body),file=f)
run=subprocess.run([os.environ['LASER'],'test',str(path),'--json'],text=True,stdout=subprocess.PIPE)
(s/'seed.json').write_text(run.stdout)
report=json.loads(run.stdout)
assert run.returncode==1 and report['failed'] and not report['entry_errors'],run.returncode
assert report['entries'][0]['status']=='complete' and not report['fuel_exhausted']
refused=set()
for case in report['entries'][0]['tests']:
    if case['status']=='passed': continue
    match=re.match(r'test_m(\d+)_',case['name'])
    assert match and case['status']=='failed',case
    refused.add(int(match[1]))
for i,(old,new) in enumerate(seeds):
    assert i in refused,old
    print(repr(old)+' -> '+repr(new))
