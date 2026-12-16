"""Use the pin's ir() with observable folding and parameter providers."""
import itertools,json,shutil
import group_runner as g
from traces import canonical
from wire import literal

def generate(seen):
    w=g.work
    s=(g.rust/'contract/cli/src/forma.rs').read_text()
    (w/'ir_impl.rs').write_text(s[s.index('fn ir('):s.index('\n}',s.index('fn ir('))+2])
    shutil.copyfile(g.oracle/'presentation.rs',w/'presentation.rs')
    g.rustc('presentation','ir-ref',deps=('serde_json',))
    sources=['','{','{}','{} ',' { \t }\n','{"hidden":1}','{"z":true, "a":2.5}\n',
             '{"library":"old","components":"old","a":[1,2],"hidden":true}']
    rows=[[s,p,e,{'Card':{'width':'値'}},l] for s,p,e,l in itertools.product(sources,(False,True),(False,True),(None,[],{'pkg':True}))]
    (w/'ir.ndjson').write_text(''.join(canonical(r)+'\n' for r in rows))
    lines=g.run(2,'reference_ir',['./ir-ref']).splitlines()
    out=[(g.oracle/'presentation.in').read_text()]
    for i,((s,p,e,c,l),line) in enumerate(zip(rows,lines,strict=True)):
        h,want=json.loads(line)
        parts=(s,h,canonical(c),canonical(l) if l is not None else '',want)
        args=','.join(f'{name}: {literal(val.encode())}' for name,val in zip(('s','h','c','l','expected'),parts,strict=True))
        out.append(f'\npub fn test_cli_ir_{i}() -> bool:\n\tfacets no_gc, fuel\n')
        out.append(f'\treturn cli_ir_case({args},p: {canonical(p)},e: {canonical(e)})\n')
    (w/'presentation_test.lsrk').write_text(''.join(out))
