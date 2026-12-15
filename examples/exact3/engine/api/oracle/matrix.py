"""Frame each stock Rust matrix observation with its inventory inputs."""
import os
from pathlib import Path
import re
import tomllib

s=Path(os.environ["EA_BUILD"])
root=Path(os.environ["RUST_TREE"])
rows=tomllib.loads((root/"engine/api/tables/completions.toml").read_text())["row"]
groups="absent draws durable replies clock shown readers submit native dialogs policy activity images observations input interface".split()

def literal(value):
    return 'b"'+''.join(f'\\x{b:02x}' for b in value.encode())+'"'

def test(name, body):
    return f"pub fn test_ea_{name}() -> bool:\n\tfacets no_gc, fuel\n\treturn {body}\n"

vectors=[]
for profile,config in [('default','default'),('selected','exact_typography+exact_native+exact_canvas_draw')]:
    log=(s/(profile+'.matrix')).read_text()
    for name in ('completion_matrix','drawing_reply_selection_matches_the_build_configuration'):
        assert 'test '+name+' ... ok' in log
    enabled=str('exact_native' in config).lower()
    active=[row for row in rows if config in row['configuration']]
    receivers=set()
    for i,row in enumerate(active):
        key=row['id']
        group=re.findall('^'+re.escape(key)+r': (\w+) (?:checked;|declared,|in both)',log,re.M)
        assert len(group)==1,(key,group)
        category=groups.index(group[0])
        flags=0
        if 0<category<15:
            flags=sum(1<<j for j,k in enumerate(('session','generation','owner')) if row['compares'][k])
        if category==15: assert row['status']=='interface'
        receivers.update(row['protocol'])
        paths=''.join(p+'\0' for p in row['protocol']+row.get('via',[]))
        absent=str(row['status']=='absent').lower()
        args=f"name: {literal(key)}, kind: {literal(row['kind'])}, protocols: {literal(paths)}, absent: {absent}, native: {enabled}"
        vectors.append(test(f'{profile}_matrix_{i}',f'ea_matrix({args})=={category*8+flags}'))
    # Every found receiver has exactly one row in the independently checked
    # inventory. Check both declarations against the build selection.
    paths=literal(''.join(p+'\0' for p in sorted(receivers)))
    canvas=str('exact_canvas_draw' in config).lower()
    vectors.append(test(profile+'_drawing_selection',f'ea_drawing_selected(canvas: {canvas}, protocols: {paths})'))
    print(profile,len(active),'rows and one drawing selection')
assert ''.join(vectors)==Path('oracle/vectors/matrix.lsrk').read_text(), 'stock matrix changed'
(s/'matrix.lsrk').write_text(Path('vendor/base/text.lsrk').read_text()+Path('oracle/matrix.lsrk').read_text()+''.join(vectors)+Path('oracle/matrix-limits.lsrk').read_text())
