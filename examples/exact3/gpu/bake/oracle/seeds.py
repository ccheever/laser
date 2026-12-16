from pathlib import Path
import json,os,subprocess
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
    ('one=fresh', 'one=uint'),
    ('one=b', 'one=a'),
    ('ranges[p]=used-(next-start)', 'ranges[p]=used'),
    ('if job[2]!=0: next=6', 'if job[2]!=0: next=5'),
]
for old,new in seeds:
    assert (s/"bake.lsrk").read_text().count(old)==1,old
    path=s/'seed.lsrk'
    path.write_text(source.replace(old,new,1))
    run=subprocess.run([os.environ['LASER'],'test',str(path),'--json'],text=True,stdout=subprocess.PIPE)
    report=json.loads(run.stdout)
    assert run.returncode==1 and report['failed'] and not report['entry_errors'],report
    print(repr(old)+' -> '+repr(new),flush=True)
