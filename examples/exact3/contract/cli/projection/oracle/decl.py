"""Replay raw test declarations with the syntax group's K lexer."""
import os, json, re, shutil, struct
from pathlib import Path
import linker

vendor=Path('vendor/syntax')
def assemble(work):
    # Use the same standalone source order as contract/syntax/oracle/join.py.
    parts=[]
    files=[Path('vendor/base')/x for x in ('fields.lsrk','text.lsrk','radix.lsrk','number.lsrk')]
    files += [vendor/'shared.lsrk']
    files += [vendor/'lex'/x for x in (vendor/'lex/sources.txt').read_text().split()]
    files.append(vendor/'oracle/adapter/view.lsrk')
    for f in files:
        code=f.read_text()
        if f.name=='fields.lsrk':
            code=code.replace('pub record ', 'record ')
        if f.name=='number.lsrk':
            header,code=code.split('\n',1)
            assert header=='from "fields.lsrk" import base_Decimal, base_Width'
        parts.append(re.sub(r'^\t+',lambda m:'  '*len(m[0]),code,flags=re.M).rstrip()+'\n')
    src=''.join(parts)
    (work/'syntax.lsrk').write_text(src)
    return src

def driver(work,inputs):
    # Every source is recorded by Rust debug printing of a string. Feed the
    # literals to rustc directly, including Unicode and escaped control bytes.
    raw=[x.split('\t',1)[0] for x in inputs.splitlines()]
    (work/'sources.rs').write_text('[\n'+',\n'.join(raw)+'\n]')
    vec=(vendor/'oracle/vectors.rs').read_text()
    defs=vec[:vec.index('fn collect(')]+vec[vec.index('fn push('):vec.index('fn main()')]
    (work/'decl.rs').write_text(defs+Path('oracle/decl.rs').read_text())
    return len(raw)

def replay(work,src):
    from replay import literal
    blob=(work/'decl.bin').read_bytes()
    tests=[]
    while blob:
        size=struct.unpack_from('<I',blob)[0]
        item=blob[4:4+size]
        n,nt,ne,nb=struct.unpack_from('<4I',item,16)
        assert 5*n<=1720 and 11*nt<=4096 and ne<=20 and nb<=2048,(n,nt,ne,nb)
        tests.append(f'pub fn test_cli_declaration_{len(tests)}() -> bool:\n  return cs_verify_vector({literal(item)})\n')
        blob=blob[4+size:]
    (work/'cases.lsrk').write_text(src+(vendor/'oracle/replay.lsrk').read_text()+'\n'+''.join(tests))
    return len(tests)

def check(root,run,artifacts,inputs):
    d=root/'decl'
    d.mkdir(exist_ok=True)
    def command(label,*args):
        return run(2,'decl_'+label,*args,cwd=d)
    compiler=os.environ['LASER']
    src=assemble(d)
    libs={}
    for line in artifacts.splitlines():
        if not line.startswith('{'):continue
        entry=json.loads(line)
        if entry['reason']=='compiler-artifact':
            for file in entry['filenames']:
                if file.endswith('.rlib'):libs[entry['target']['name']]=file
    count=driver(d,inputs)
    stats={}
    install=(vendor/'oracle/adapter/install.py').resolve()
    command('stage','env','TMPDIR='+str(root),'python3',install)
    build=json.loads(command('build',compiler,'build','syntax.lsrk','--release','--lean','--target=native64',
                             '--emit-abi','abi','--static-lib','libsyntax.a','--json'))
    assert build['ok'] and build['verification_mode']=='lean4'
    stats['native']={key:build[key] for key in ('lean_total','lean_approved','lsri_hash')}
    rust=['rustc','--edition=2021','-Cpanic=abort','-O','-Ldependency=../deps']
    command('bindings',*rust,'--crate-type=rlib','--crate-name','syntax_ffi','abi/syntax.rs','-Lnative=.','-lstatic=syntax')
    command('parser',*rust,'--crate-type=rlib','--crate-name','syntax_k','work/contract/syntax/src/lib.rs',
            '--extern','exact_motion='+libs['exact_motion'],'--extern','syntax_ffi=libsyntax_ffi.rlib')
    command('link',*rust,'decl.rs','-Ldependency=.','--extern','contract_syntax='+libs['contract_syntax'],
            '--extern','syntax_k=libsyntax_k.rlib')
    out=command('compare','./decl')
    print(out)
    stats.update(dict((k,int(v)) for k,v in re.findall(r'(\w+) (\d+)',out)))
    assert stats['inputs']==count and stats['generated']>=1_000_000
    assert replay(d,src)==count
    tests=json.loads(command('test',compiler,'test','cases.lsrk','--pilot-fuel','200000000','--json'))
    assert tests['ok'] and tests['passed']==count and len(tests['arms'])==3
    linker.tested(tests,'cases.lsrk')
    stats['replay']=tests
    (d/'verify.lsrk').write_text(src+(vendor/'oracle/replay.lsrk').read_text()+'''
@export_abi
pub fn cli_check_decl(blob: Slice[u8]) -> bool:
  facets fuel
  return cs_verify_vector(blob)
''')
    stats['wasm_build']=json.loads(command('wasm_build',compiler,'build','verify.lsrk','--release','--lean',
           '--target=wasm32','--wasm-ld-arg','-zstack-size=1048576','--wasm-export','laser_cli_check_decl',
           '-o','verify.wasm','--json'))
    shutil.copy('oracle/decl.js',d)
    stats['wasm']=json.loads(command('wasm','node','decl.js'))
    assert stats['wasm']['checked']==count
    return stats
