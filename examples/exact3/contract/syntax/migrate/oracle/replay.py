import json
from pathlib import Path
tests = [Path("migration.lsrk").read_text()]
for i,line in enumerate(Path("ids").read_text().splitlines()):
    s,a,b = line.split('\t')
    tests.append(f'''fn test_cs_mg_id_{i}() -> bool:
  return cs_is_retired(b"{s}")=={a} and cs_is_slate_legacy(b"{s}")=={b}
''')
here=Path(__file__).parent
tests.append((here/'replay.lsrk').read_text())
tests.append((here/"private.lsrk").read_text())
def literal(h):
    return 'b"'+''.join('\\x%02x'%b for b in bytes.fromhex(h))+'"'
cases={'P':('parse','src mode ids lengths want kept', [1,4]),
       'A':('apply','src data text marks want',[]),
       'W':('press','src owners attrs positions tokens text requests status span want',[7]),
       'R':('retired','src data text rows sorted',[])}
frames=[line.split(" ") for line in Path("observed.txt").read_text().splitlines()]
assert frames==[json.loads(line) for line in (here/"observed.jsonl").read_text().splitlines()]
for i,(tag,*args) in enumerate(frames):
    assert tag in cases
    name,keys,numbers=cases[tag]
    assert len(keys.split())==len(args)
    params=', '.join(key+': '+(v if j in numbers else literal(v))
                     for j,(key,v) in enumerate(zip(keys.split(),args)))
    tests.append(f'fn test_cs_mg_{name}_{i}() -> bool:\n  return cs_mg_{name}_case({params})\n')
Path('replay.lsrk').write_text('\n'.join(tests))
