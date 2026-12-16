"""Exercise the actual vNext and repair inputs."""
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
                cli/'shared/bake_eval.lsrk',cli/'vendor/contract/syntax/shared/edits.lsrk']:
        shutil.copyfile(src,work/src.name)
    for name in ['fields','text','number','pull','radix','json']:
        shutil.copyfile(cli/'vendor/base'/(name+'.lsrk'),work/(name+'.lsrk'))
    results=(common/'boundary.in').read_text().split('fn cli_corpus_suffix')[0]
    results=results.replace('import base_compare','import base_validate')
    tests=[results]
    plans=[(work/'round_test.lsrk').read_text()]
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
            if line.startswith('query\t'):
                data=bytes.fromhex(line.split('\t')[1])
                add('query',f'base_validate(s: {literal(data)})=={len(data)}')
            if line.startswith('repair\t'):
                _,src,patch,expected=line.split('\t')
                lo,hi,text,end=patch.split(',')
                assert not end
                add('repair',f'cli_corpus_repair(src: {literal(bytes.fromhex(src))},lo: {lo},hi: {hi},'
                             f'replacement: {literal(bytes.fromhex(text))},expected: {literal(bytes.fromhex(expected))})')
        for h,frame,op,body,ids in decode((root/f'calls{index}.bin').read_bytes(),(root/f'answers{index}.bin').read_bytes()):
            kind={0:0,1:1,9:4,22:0,10:3}.get(op,4294967295)
            if kind!=4294967295 or ids:
                errors=len(ids.split(b',')) if ids else 0
                add('reply',f'cli_corpus_result(kind: {kind},operation: {op},index: {serial},length: {len(body)},'
                             f'ids: {literal(ids)},errors: {errors})')
            serial+=1
            if body and op in (38,39):
                add('json',f'base_accept(s: {literal(body)})')
            if body and op in (17,44):
                add('format',f'base_validate(s: {literal(body)})=={len(body)}')
            if body and op==41:
                # Replay one contiguous substitution from the before/after texts.
                src=frame[32:32+h[0]]
                lo=0
                end=0
                while lo<min(len(src),len(body)) and src[lo]==body[lo]:lo+=1
                while end<min(len(src),len(body))-lo and src[-end-1]==body[-end-1]:end+=1
                patch=body[lo:len(body)-end]
                add('rewrite',f'cli_corpus_repair(src: {literal(src)},lo: {lo},hi: {len(src)-end},'
                              f'replacement: {literal(patch)},expected: {literal(body)})')
            if body and op==22:
                plans.append(f'pub fn test_cli_additional_{serial}() -> bool:\n'
                             f'\treturn cli_verify_plan(data: {literal(body)},entry: b"")\n')
    import hashlib
    (work/'results.sha256').write_text(hashlib.sha256(''.join(tests).encode()).hexdigest()+'\n')
    (work/'round_test.lsrk').write_text('\n'.join(plans))
    (work/'results_test.lsrk').write_text('\n'.join(tests))
if __name__=='__main__':
    import os
    generate(Path(os.environ['C']),Path.cwd())
