from pathlib import Path as P

def harvest(engine,work,run):
    source=(engine/'src/publish.rs').read_text()
    parts=[]
    for name in ['set_row_pairs','attach_row_pairs']:
        start=source.index('fn '+name+'(')
        parts.append(source[start:source.index('\n    }',start)+6])
    (work/'pair_methods.rs').write_text('impl<const SELECT:u32> CoreEngine<SELECT>{\n'+'\n'.join(parts)+'\n}')
    run('rustc','--edition=2021','-O','oracle/pairs.rs','-o',work/'pairs')
    return run(work/'pairs')

def tests(rows):
    code=''
    for i,line in enumerate(rows.splitlines()):
        s,c,w,r,p,stored,expected=map(int,line.split())
        def bit(x):
            return ['false','true'][x]
        code+=f"""
@export_abi
fn test_ce_publish_pairs_{i}() -> bool:
    let stored=ce_set_row_pairs(windows:{bit(s)},current:0,requested:{c})
    let grant=ce_publish_attach(windows:{bit(s)},configured:stored!=0,whole:{w},removals:{bit(r)},parents:{bit(p)})
    return stored=={stored} and grant=={bit(expected)}
""".replace('    ','\t')
    return code

def matcher():
    import json,struct
    def words(values):
        return 'b"'+''.join('\\x%02x'%b for b in struct.pack('<%dI'%len(values),*values))+'"'
    code=P('oracle/matcher.lsrk').read_text()
    rows=P('oracle/matcher.jsonl').read_text().splitlines()
    assert rows
    for i,line in enumerate(rows):
        mode,images,packet,answers,expected=json.loads(line)
        code+=f'\n@export_abi\nfn test_ce_publish_matcher_{i}() -> bool:\n'
        code+=f'\treturn ce_pair_trace(indexed:{str(bool(mode)).lower()},images:{str(images).lower()},packet:{words(packet)},answers:{words(answers)},expected:{words(expected)})\n'
    return code
