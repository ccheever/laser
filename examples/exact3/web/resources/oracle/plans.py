"""Compile a private test module with the pinned crate. Compare every byte."""
from pathlib import Path as P
import os, subprocess, shutil

work=P(os.environ['TMPDIR'])
vectors=P('oracle/plans.tsv')
tree=work/'linked'


def collect(record=False):
    rust=P(os.environ['RUST_TREE'])
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    original=rust/'web'
    for path in ('build.rs','src/resource.rs','src/resource_heading.rs','src/lib.rs'):
        shutil.copyfile(original/path, tree/'web'/path)
    src=tree/'web/src'
    shutil.copyfile('oracle/plans.rs',src/'web_resources_oracle.rs')
    shutil.copyfile('oracle/plan_headings.rs',src/'plan_headings.rs')
    with (src/'lib.rs').open('a') as lib:
        lib.write('\n#[cfg(test)] mod web_resources_oracle;\n')
    path=work/'plans.tsv'
    path.unlink(missing_ok=True)
    args=['cargo','test','--offline','--locked','-p','exact-static-web','--lib','web_resources_harvest']
    log=work/'reference.log'
    with log.open('w') as out:
        task=subprocess.run(args,cwd=tree,stdout=out,stderr=subprocess.STDOUT,
            env=dict(os.environ,RESOURCE_VECTORS=str(path),RUST_TEST_THREADS='2'))
    if task.returncode or 'test result: ok. 1 passed' not in log.read_text():
        raise RuntimeError(log.read_text()[-4000:])
    # An explicit dash represents an empty final byte string in the TSV.
    stored=path.read_bytes().replace(b'\t\n',b'\t-\n')
    if record: vectors.write_bytes(stored)
    assert vectors.read_bytes()==stored
    receipt=dict(command=args,passed=1,vectors=len(vectors.read_text().splitlines()))
    if record:
        import json
        P('oracle/plan-harvest.json').write_text(json.dumps(receipt,indent=2)+'\n')
    return receipt

def cases(lit):
    for i,line in enumerate(vectors.read_text().splitlines()):
        kind,label,*parts=line.split('\t')
        lines=[f'pub fn test_web_resources_plan_{kind}_{i}() -> bool:', 'facets no_gc, fuel']
        if kind=='keys':
            bits,answer=parts
            fields='instances session uses joined indexed scoped framed owned delayed_owned'.split()
            args=', '.join(f'{f}: {b}' for f,b in zip(fields,bits))
            lines.append(f'return web_resource_repeat_keys_qualified({args})=={answer}')
        else:
            value=parts.pop()
            data=b'' if value=='-' else bytes.fromhex(value)
            n=len(data)
            lines.append(f'var dst: FixedArray[u8,{max(n,2)}]=fixed_new()')
            if kind in ('heading','tag'):
                level,status=parts
                lines+= [f'let a=web_resource_heading_step(state: 0, binding: 1, kind: 0, text: b"{label}", level: 0)',
                         f'let b=web_resource_heading_step(state: as_u32(a), binding: 2, kind: 1, text: b"", level: {level})']
                if kind=='tag' and level=='0': lines[-1]='let b=a'
                call='web_resource_heading_emit(state: as_u32(b), edit dst: dst.as_mut_slice())'
                if int(status):
                    lines.append(f'if {call}!={status}: return false')
                    call='web_resource_failure(code: 6, edit dst: dst.as_mut_slice())'
            elif kind=='each':
                flat,scoped=parts
                call=f'web_resource_each_runtime(source: WEB_RESOURCES_RUNTIME, flat: {flat}, scoped: {scoped}, edit dst: dst.as_mut_slice())'
            else:
                assert kind=='quote'
                s=bytes.fromhex(parts[0])
                lines.append(f'var tmp: FixedArray[u8,{6*len(s)+2}]=fixed_new()')
                call=f'web_resource_quote(s: {lit(s)}, edit scratch: tmp.as_mut_slice(), edit dst: dst.as_mut_slice())'
            lines+= [f'if {call}!={n}: return false',f'return dst.as_slice().eq_at(0,{lit(data)})']
        yield '\n\t'.join(lines)+'\n'

if __name__=='__main__': print(collect(True))
