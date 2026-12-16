"""Non-source arguments, scripted producer replies and CLI publications."""
from pathlib import Path
import json
import extras
import shutil
from vectors import decode, literal


def generate(cli, work, oracle):
    base=cli/'vendor/base'
    for m in ['text','fields','number','json','radix','pull']:
        shutil.copyfile(base/(m+'.lsrk'),work/(m+'.lsrk'))
    for src in [cli/'shared.lsrk',cli/'shared/compile_call.lsrk',cli/'shared/diagnostics.lsrk',
                cli/'vendor/contract/syntax/shared/edits.lsrk']:
        shutil.copyfile(src,work/src.name)
    for m in ['root','exports','workspace_policy','glob','manifest']:
        shutil.copyfile(cli/'paths'/(m+'.lsrk'),work/(m+'.lsrk'))
    shutil.copyfile(cli/'shared/bake_eval.lsrk',work/'bake_eval.lsrk')
    snippets=[(oracle/f).read_text() for f in ['boundary.in','extra.in','manifest.in']]
    lines='\n'.join(snippets).splitlines()
    tests=['\n'.join([s for s in lines if s.startswith('from ')]+[s for s in lines if not s.startswith('from ')])]
    plans=[]
    envelopes=[(oracle/'collection.lsrk').read_text()]
    def test(key,expr,body=''):
        tests.append(f'pub fn test_cli_{key}_{len(tests)}() -> bool:\n{body}\treturn {expr}\n')
    serial=0
    for group,name,index,count,status in json.loads((work/'observed.json').read_text()):
        root=work/group
        lines=(root/f'{index}.log').read_text().splitlines()
        extras.emit(lines,test,plans)
        advised=[]
        helpers=[]
        statics=[]
        widgets=[]
        for line in lines:
            fields=line.split('\t')
            if fields[0]=='repair':
                _,src,patch,expected=fields
                lo,hi,text,end=patch.split(',')
                assert not end
                test('repair',f'cli_corpus_repair(src: {literal(bytes.fromhex(src))},lo: {lo},hi: {hi},'
                              f'replacement: {literal(bytes.fromhex(text))},expected: {literal(bytes.fromhex(expected))})')
            if fields[0]=='static':
                statics.append(fields[1:])
            if fields[0]=='widget':
                widgets.append(fields[1:])
            if fields[0]=='helper':
                helpers.append(fields[1:])
        for header,frame,op,body,ids in decode((root/f'calls{index}.bin').read_bytes(),
                                              (root/f'answers{index}.bin').read_bytes()):
            kind={0:0,1:1,9:4,10:3,11:6}.get(op,4294967295)
            if kind!=4294967295 or ids:
                errors=len(ids.split(b',')) if ids else 0
                test('reply',f'cli_corpus_result(kind: {kind},operation: {op},index: {serial},length: {len(body)},'
                             f'ids: {literal(ids)},errors: {errors})')
            serial+=1
            if op==11: advised=ids.split(b',')
            if op in (14,15):
                a,b,c=map(literal,advised)
                flag='true' if op==14 else 'false'
                test('build',f'cli_corpus_build(rendered: {literal(body)},json: {flag},a: {a},b: {b},c: {c})')
            if op==2:
                envelopes.append(f'pub fn test_cli_envelope_{serial}() -> bool:\n'
                                 f'\treturn cli_verify_collection(source: {literal(body)})\n')
            if op==1 and statics:
                for file,real,data in statics:
                    test('static',f'cli_corpus_static(name: {literal(file.encode())},resolved: {literal(real.encode())},'
                                  f'data: {literal(bytes.fromhex(data))},error: {literal(ids)})')
                statics=[]
            if op==6:
                kind,component,props,refresh,families,secret,preview=widgets.pop(0)
                assert secret in ('true','false')
                for input in [kind,component,props,refresh,families]: assert input
                test('preview',f'base_accept(s: {literal(preview.encode())})')
            if op==12:
                out='\tvar dst: Arena[u8]=arena_new(0)\n'
                for p,data in helpers:
                    out+=(f'\tif not cli_corpus_append(path: {literal(p.encode())},data: {literal(bytes.fromhex(data))},'
                          'edit dst:): return false\n')
                test('tree',f'base_compare(a: dst.as_slice(),b: {literal(body)})==0',out)
                helpers=[]
        assert not statics and not helpers and not widgets
    (work/'baked_test.lsrk').write_text((oracle/'round.in').read_text()+'\n'+'\n'.join(plans))
    (work/'boundary_test.lsrk').write_text('\n'.join(tests))
    (work/'envelope_test.lsrk').write_text('\n'.join(envelopes))

if __name__=='__main__':
    import os
    generate(Path(os.environ['C']),Path.cwd(),Path(__file__).parent)
