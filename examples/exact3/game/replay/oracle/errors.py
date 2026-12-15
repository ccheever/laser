"""Call every stock declaration at representative values, retaining its actual output."""
import re,shutil
def prepare(r,s):
    for name in ['refusal','cause']:
        shutil.copy(r/'src'/(name+'.rs'),s)
    rows=re.findall(r'^    (\w+)\((.*?)\) = "E(\d+)":', (r/'src/refusal.rs').read_text(),re.M)
    out=[]
    for name,params,code in rows:
        args=[]
        for item in params.split(', '):
            if not item: continue
            ty=item.split(': ')[1]
            v=['171','4','7'][len(args)]
            args.append({'String':'"Ray".into()', 'Fragment':'refusal::frame_messages().0',
                        "&'static str":'"Ray"'}.get(ty,v))
        out.append(f'    sample("{name}",refusal::{name}({",".join(args)}));')
    assert len(out)==119
    (s/'declarations.rs').write_text('fn declarations(){\n'+'\n'.join(out)+'\n}\n')
    tests=(r/'tests/refusals.rs').read_text()
    integers=tests[tests.index('fn integers()'):].split('\n}')[0]+'\n}\n'
    (s/'integers.rs').write_text(integers)
