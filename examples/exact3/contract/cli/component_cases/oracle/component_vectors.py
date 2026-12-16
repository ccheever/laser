"""Exercise the actual component and inline inputs."""
from pathlib import Path
import json
import shutil
import vectors

from vectors import decode,literal

def generate(cli,work):
    common=cli/'corpus_cases/oracle'
    assert not vectors.emit_vectors(work,common,split=True)
    for name in ['plan','records']:
        shutil.copyfile(cli/'vendor/plan/shared'/(name+'.lsrk'),work/(name+'.lsrk'))
    for src in [cli/'shared.lsrk',cli/'shared/compile_call.lsrk',cli/'shared/diagnostics.lsrk',
                cli/'shared/bake_eval.lsrk']:
        shutil.copyfile(src,work/src.name)
    for name in ['fields','text','number','pull','radix','json']:
        shutil.copyfile(cli/'vendor/base'/(name+'.lsrk'),work/(name+'.lsrk'))
    results=(common/'boundary.in').read_text().split('fn cli_corpus_repair')[0]
    results='\n'.join(line for line in results.splitlines() if not line.startswith(('from "edits.', 'from "text.', 'from "json.')))

    import hashlib
    pairs=[]
    tests=[results]
    verifier=(work/'round_test.lsrk').read_text()
    assert verifier.count('FixedArray[u32,4096]')==1
    plans=[verifier.replace('FixedArray[u32,4096]','FixedArray[u32,32768]')]
    def add(key,expr):
        tests.append(f'pub fn test_cli_{key}_{len(tests)}() -> bool:\n\treturn {expr}\n')
    serial=0
    for group,name,index,count,status in json.loads((work/'observed.json').read_text()):
        root=work/group
        lines=(root/f'{index}.log').read_text().splitlines()
        for line in lines:
            if line.startswith('warning\t'):
                _,name,number=line.split('\t')
                add('warning',f'cli_corpus_result(kind: 4294967295,operation: 22,index: {number},length: 0,ids: {literal(name.encode())},errors: 1)')
            if line.startswith('paired\t'):
                pairs.append(line)
                data=bytes.fromhex(line.split('\t')[1])
                plans.append(f'pub fn test_cli_pair_{len(plans)}() -> bool:\n'
                             f'\treturn cli_verify_plan(data: {literal(data)},entry: b"")\n')
            if line.startswith('refusal\t'):
                pairs.append(line)
                error=line.split('\t')[1]
                add('refusal',f'cli_corpus_result(kind: 4294967295,operation: 51,index: {len(pairs)},length: 0,ids: {literal(error.encode())},errors: 1)')
            if line.startswith('bake\t'):
                _,before,after,outcome=line.split('\t')
                for data in [before,after]:
                    if not data:continue
                    plans.append(f'pub fn test_cli_baked_{len(plans)}() -> bool:\n'
                                 f'\treturn cli_verify_plan(data: {literal(bytes.fromhex(data))},entry: b"")\n')
        for h,frame,op,body,ids in decode((root/f'calls{index}.bin').read_bytes(),(root/f'answers{index}.bin').read_bytes()):
            kind={0:0,1:1,9:4,22:0,28:0,35:1,46:0,47:3,48:1}.get(op,4294967295)
            if kind!=4294967295 or ids:
                errors=len(ids.split(b',')) if ids else 0
                add('reply',f'cli_corpus_result(kind: {kind},operation: {op},index: {serial},length: {len(body)},'
                             f'ids: {literal(ids)},errors: {errors})')
            serial+=1
            if body and op in (22,35,46,47,48):
                plans.append(f'pub fn test_cli_additional_{serial}() -> bool:\n'
                             f'\treturn cli_verify_plan(data: {literal(body)},entry: b"")\n')
    print(len(pairs),'paired answers')
    (work/'pairs.sha256').write_text(hashlib.sha256('\n'.join(pairs).encode()).hexdigest()+'\n')
    (work/'round_test.lsrk').write_text('\n'.join(plans))
    (work/'results_test.lsrk').write_text('\n'.join(tests))
if __name__=='__main__':
    import os
    generate(Path(os.environ['C']),Path.cwd())
