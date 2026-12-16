"""Publish original and post-bake plans, collection envelopes and diagnostics."""
from pathlib import Path
import json
import shutil
import vectors
from vectors import decode,literal

def generate(cli,work):
    common=cli/'corpus_cases/oracle'
    assert not vectors.emit_vectors(work,common)
    for name in ['plan','records']:
        shutil.copyfile(cli/'vendor/plan/shared'/(name+'.lsrk'),work/(name+'.lsrk'))
    for src in [cli/'shared.lsrk',cli/'shared/compile_call.lsrk',cli/'shared/diagnostics.lsrk',
                cli/'shared/bake_eval.lsrk']:
        shutil.copyfile(src,work/src.name)
    for name in ['fields','text','number','pull','radix','json']:
        shutil.copyfile(cli/'vendor/base'/(name+'.lsrk'),work/(name+'.lsrk'))
    results=(common/'boundary.in').read_text().split('fn cli_corpus_repair')[0]
    results='\n'.join(line for line in results.splitlines() if not line.startswith(('from "edits.', 'from "text.')))
    results='from "text.lsrk" import base_find, base_compare\n'+results
    tests=[results]
    envelopes=[(common/'collection.lsrk').read_text()]
    plans=[(work/'round_test.lsrk').read_text()]
    def add(key,expr):
        tests.append(f'pub fn test_cli_{key}_{len(tests)}() -> bool:\n\treturn {expr}\n')
    serial=0
    for group,name,index,count,status in json.loads((work/'observed.json').read_text()):
        root=work/group
        lines=(root/f'{index}.log').read_text().splitlines()
        for line in lines:
            if line.startswith('bake\t'):
                _,before,after,outcome=line.split('\t')
                for data in [before,after]:
                    if not data:continue
                    plans.append(f'pub fn test_cli_baked_{len(plans)}() -> bool:\n'
                                 f'\treturn cli_verify_plan(data: {literal(bytes.fromhex(data))},entry: b"")\n')
        for h,frame,op,body,ids in decode((root/f'calls{index}.bin').read_bytes(),(root/f'answers{index}.bin').read_bytes()):
            kind={0:0,1:1}.get(op,4294967295)
            if kind!=4294967295 or ids:
                errors=len(ids.split(b',')) if ids else 0
                add('reply',f'cli_corpus_result(kind: {kind},operation: {op},index: {serial},length: {len(body)},'
                             f'ids: {literal(ids)},errors: {errors})')
            serial+=1
            if op==2 and body:
                envelopes.append(f'pub fn test_cli_envelope_{serial}() -> bool:\n'
                                 f'\treturn cli_verify_collection(source: {literal(body)})\n')
            if op==19:
                add('symbols',f'base_accept(s: {literal(body)})')
            if op==20:
                src=frame[32:32+h[0]]
                if ids:
                    add('unchanged',f'base_compare(a: {literal(src)},b: {literal(body)})==0')
                else:
                    add('migrate',f'base_find(s: {literal(body)},needle: b"-exact-press-scale",start: 0)<0')
    (work/'round_test.lsrk').write_text('\n'.join(plans))
    (work/'results_test.lsrk').write_text('\n'.join(tests))
    (work/'envelope_test.lsrk').write_text('\n'.join(envelopes))

if __name__=='__main__':
    import os
    generate(Path(os.environ['C']),Path.cwd())
