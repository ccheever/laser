"""Only the alternate K archive can supply this diagnostic through the public entry."""
import os,subprocess
from pathlib import Path
here=Path.cwd()
challenge=here/'challenge'
challenge.mkdir()
text=(here/'norm.lsrk').read_text()
old=' names no component declared in this file"'
assert text.count(old)==1
(challenge/'norm.lsrk').write_text(text.replace(old,' returned by challenge K library"'))
subprocess.run([os.environ['LASER'],'build','norm.lsrk','--dev','--lean','--force-all-checks',
                '--emit-abi','abi','--static-lib','libnorm.a'],cwd=challenge,check=True)
lib=challenge/'libnorm_ffi.rlib'
subprocess.run(['rustc','--edition','2024','--crate-name','norm_ffi','--crate-type','rlib',
                'abi/norm.rs','-O','-L',challenge,'-l','static=norm','-o',lib],cwd=challenge,check=True)
env=dict(os.environ,NORM_CHALLENGE='1',CARGO_ENCODED_RUSTFLAGS='\x1f'.join(
    ['-L',f'dependency={challenge}','--extern',f'norm_ffi={lib}']))
def probe(name,positive):
    log=here/(name+'.log')
    with log.open('w') as f:
        proc=subprocess.run(['cargo','test','--offline','--locked','-p','contract-syntax',
                         '--test','norm_probe','k_answer','--','--exact','--nocapture'],
                         cwd='work',env=env,stdout=f,stderr=subprocess.STDOUT)
    result=log.read_text()
    if positive:
        ok=proc.returncode==0 and 'test result: ok. 1 passed' in result
    else:
        ok=proc.returncode!=0 and 'test result: FAILED' in result and 'K answer not observed' in result
    assert ok,result[-3000:]
    print(name,'passed' if positive else 'refused')
probe('challenge',True)
path=Path('contract/syntax/src/normalize_vnext.rs')
stock=(Path(os.environ['RUST_TREE'])/path).read_text()
start=stock.index('{',stock.index('pub fn normalize_merged'))+1
stock=stock[:start]+'\n    if std::env::var_os("NORM_SKIP").is_some(){return Ok(());}\n'+stock[start:]
target=Path('work')/path
overlay=target.read_text()
discard=target.with_name('norm_discard.rs')
try:
    target.write_text(stock)
    probe('rust-only',False)
    discard.write_text(overlay)
    target.write_text(stock[:start]+'\n    let _ = dropped::normalize_merged(&mut file.clone());'+
                      stock[start:]+'\n#[path="norm_discard.rs"] mod dropped;\n')
    probe('discard',False)
finally:
    target.write_text(overlay)
    discard.unlink(missing_ok=True)
