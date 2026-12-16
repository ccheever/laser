"""Exercise the actual warning and stack depth inputs."""
from pathlib import Path
import json
import shutil
import vectors
import depth

from vectors import decode,literal

def generate(cli,work):
    common=cli/'corpus_cases/oracle'
    tests=[]
    def stream(header,frame):
        size,_,_,_,rows,n,e,_=header
        if size<64000 and 5*rows+11*(4*rows+3 if e else n)<140000: return False
        tests.append(depth.pack(frame,literal,len(tests)))
        return True
    assert not vectors.emit_vectors(work,common,stream)
    head=(work/'syntax.lsrk').read_text()+'\n'+(Path(__file__).parent/'depth.in').read_text()
    (work/'depth_test.lsrk').write_text(head+'\n'+'\n'.join(tests))
    print(len(tests),'streamed')
    for name in ['plan','records']:
        shutil.copyfile(cli/'vendor/plan/shared'/(name+'.lsrk'),work/(name+'.lsrk'))
    for src in [cli/'shared.lsrk',cli/'shared/compile_call.lsrk',cli/'shared/diagnostics.lsrk',
                cli/'shared/bake_eval.lsrk']:
        shutil.copyfile(src,work/src.name)
    for name in ['fields','text','number','pull','radix','json']:
        shutil.copyfile(cli/'vendor/base'/(name+'.lsrk'),work/(name+'.lsrk'))
    results=(common/'boundary.in').read_text().split('fn cli_corpus_repair')[0]
    results='\n'.join(line for line in results.splitlines() if not line.startswith(('from "edits.', 'from "text.')))

    tests=[results]
    # The plan codec needs five words per derive plus slot and argument rows.
    # This group includes two 3,000-derive fixtures in reverse source orders.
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
            if line.startswith('bake\t'):
                _,before,after,outcome=line.split('\t')
                for data in [before,after]:
                    if not data:continue
                    plans.append(f'pub fn test_cli_baked_{len(plans)}() -> bool:\n'
                                 f'\treturn cli_verify_plan(data: {literal(bytes.fromhex(data))},entry: b"")\n')
        for h,frame,op,body,ids in decode((root/f'calls{index}.bin').read_bytes(),(root/f'answers{index}.bin').read_bytes()):
            if op==14:
                add('build',f'base_accept(s: {literal(body)})')
            kind={0:0,1:1,9:4,10:3,22:0,28:0,29:3}.get(op,4294967295)
            if kind!=4294967295 or ids:
                errors=len(ids.split(b',')) if ids else 0
                add('reply',f'cli_corpus_result(kind: {kind},operation: {op},index: {serial},length: {len(body)},'
                             f'ids: {literal(ids)},errors: {errors})')
            serial+=1
            if body and op in (22,29):
                plans.append(f'pub fn test_cli_additional_{serial}() -> bool:\n'
                             f'\treturn cli_verify_plan(data: {literal(body)},entry: b"")\n')
    (work/'round_test.lsrk').write_text('\n'.join(plans))
    (work/'results_test.lsrk').write_text('\n'.join(tests))
if __name__=='__main__':
    import os
    generate(Path(os.environ['C']),Path.cwd())
