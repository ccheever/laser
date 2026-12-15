import json, re, collections, hashlib
from pathlib import Path
from replay import tests


def audit_source(code):
    decl=re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',code,re.M)
    repeated=[key for key,count in collections.Counter(decl).items() if count>1]
    if repeated:
        raise ValueError('duplicate K declarations '+str(repeated))
    stripped=re.sub(r'b"(?:[^"\\]|\\.)*"','b""',code)
    return dict(declarations=len(decl),duplicates=repeated,
                i64_slices=stripped.count('Slice[i64]'), arenas=stripped.count('arena_new('),
                largest_fixed_elements=max(map(int,re.findall(r'FixedArray\[\w+, *(\d+)',stripped))))


def wasm(run,laser,work,code):
    cases='\n'.join(tests())
    names=re.findall(r'^pub fn (test_\w+)\(',cases,re.M)
    assert names and len(names)==len(set(names))
    # Wrapping each test individually keeps the stack bounded and gives
    # the runner an error location even when a checked operation traps.
    exports=cases.replace('pub fn test_', '@export_abi\npub fn test_')
    (work/'portable.lsrk').write_text(code+'\n'+exports)
    build=json.loads(run(laser,'build','portable.lsrk','--target=wasm32','--release','--lean',
                         '--wasm-ld-arg','-zstack-size=8388608','-o','portable.wasm','--json'))
    assert build['ok'] and build['verification_mode']=='lean4'
    (work/'cases.json').write_text(json.dumps(names))
    (work/'portable.cjs').write_bytes(Path('oracle/portable.cjs').read_bytes())
    count=int(run('node','portable.cjs'))
    assert count==len(names)
    return dict(passed=count,approved=build['lean_approved'],residual=build['lean_total']-build['lean_approved'],
                bytes=build['wasm_bytes'],sha256=hashlib.sha256((work/'portable.wasm').read_bytes()).hexdigest())
