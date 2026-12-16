"""Exercise the actual style and terminal inputs."""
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
    results='\n'.join(line for line in results.splitlines() if not line.startswith(('from "edits.', 'from "text.', 'from "json.')))

    tests=[results]
    commands=[]
    info=[]
    formatted={}

    terminal=(common/'round.in').read_text()
    terminal=terminal[terminal.index('fn cli_verify_plan'):].replace('cli_verify_plan','cli_verify_terminal').replace('var mode: u32=0','var mode: u32=1')
    plans=[(work/'round_test.lsrk').read_text()]
    def add(key,expr):
        tests.append(f'pub fn test_cli_{key}_{len(tests)}() -> bool:\n\treturn {expr}\n')
    serial=0
    for group,name,index,count,status in json.loads((work/'observed.json').read_text()):
        root=work/group
        lines=(root/f'{index}.log').read_text().splitlines()
        for line in lines:
            if line.startswith('vocab\t'):
                _,args,status,out,err=line.split('\t')
                commands.append((args.split(','),(int(status),bytes.fromhex(out).decode(),bytes.fromhex(err).decode())))
            if line.startswith('info\t'):info.append(line)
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
            kind={0:0,1:1,9:4,10:3,22:0,28:0,29:3}.get(op,4294967295)
            if kind!=4294967295 or ids:
                errors=len(ids.split(b',')) if ids else 0
                add('reply',f'cli_corpus_result(kind: {kind},operation: {op},index: {serial},length: {len(body)},'
                             f'ids: {literal(ids)},errors: {errors})')
            serial+=1
            if op==31 and body:
                # The second invocation receives the first one's stdout.
                source=frame[32:32+h[0]]
                if source in formatted:
                    add('idempotence',f'cli_format_equal(a: {literal(formatted[source])},b: {literal(body)})')
                formatted[body]=body
            if body and op in (22,27,28,29):
                entry='terminal' if op==27 else 'plan'
                plans.append(f'pub fn test_cli_additional_{serial}() -> bool:\n'
                             f'\treturn cli_verify_{entry}(data: {literal(body)},entry: b"")\n')
    from style_commands import stage
    stage(cli,work,commands,info,literal)
    tests.append('fn cli_format_equal(a,b: Slice[u8]) -> bool:\n\treturn a.len==b.len and a.eq_at(0,b)\n')
    plans.append(terminal)
    (work/'round_test.lsrk').write_text('\n'.join(plans))
    (work/'results_test.lsrk').write_text('\n'.join(tests))
if __name__=='__main__':
    import os
    generate(Path(os.environ['C']),Path.cwd())
