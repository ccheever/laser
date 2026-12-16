"""Exercise the actual route, window and page inputs."""
from pathlib import Path
import json
import shutil
import vectors
import hashlib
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
    results='\n'.join(line for line in results.splitlines() if not line.startswith(('from "edits.', 'from "text.', 'from "json.')))

    tests=[results]
    shutil.copyfile(cli/'vendor/base/digest.lsrk',work/'digest.lsrk')
    pages=[(Path(__file__).parent/'pages.in').read_text()]
    images=hashlib.sha256()
    plans=[(work/'round_test.lsrk').read_text()]
    def add(key,expr):
        tests.append(f'pub fn test_cli_{key}_{len(tests)}() -> bool:\n\treturn {expr}\n')
    serial=0
    for group,name,index,count,status in json.loads((work/'observed.json').read_text()):
        root=work/group
        lines=(root/f'{index}.log').read_text().splitlines()
        wire=None
        for line in lines:
            if line.startswith('page\t'):
                _,field,data=line.split('\t')
                pages.append(f'pub fn test_cli_page_{len(pages)}() -> bool:\n'
                             f'\treturn cli_check_page(data: {literal(bytes.fromhex(data))},field: {field})\n')
                images.update(line.encode())
            if line.startswith('wire '):
                wire=bytes.fromhex(line.split()[1])
                images.update(wire)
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
            kind={0:0,1:1,9:4,22:0,28:0}.get(op,4294967295)
            if kind!=4294967295 or ids:
                errors=len(ids.split(b',')) if ids else 0
                add('reply',f'cli_corpus_result(kind: {kind},operation: {op},index: {serial},length: {len(body)},'
                             f'ids: {literal(ids)},errors: {errors})')
            serial+=1
            if body and op==22:
                plans.append(f'pub fn test_cli_additional_{serial}() -> bool:\n'
                             f'\treturn cli_verify_plan(data: {literal(body)},entry: b"")\n')
            if wire:
                assert op==1 and body
                pages.append(f'pub fn test_cli_wire() -> bool:\n'
                             f'\treturn cli_wire_digest(data: {literal(body)},expected: {literal(wire)})\n')
    assert len(pages)==24
    (work/'pages_test.lsrk').write_text('\n'.join(pages))
    (work/'pages.sha256').write_text(images.hexdigest()+'\n')
    (work/'round_test.lsrk').write_text('\n'.join(plans))
    (work/'results_test.lsrk').write_text('\n'.join(tests))
if __name__=='__main__':
    import os
    generate(Path(os.environ['C']),Path.cwd())
