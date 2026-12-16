"""Exercise the render tests that call exact-governs directly, using its unmodified adapter."""
from pathlib import Path
import fcntl,json,os,re,shutil,subprocess,sys,tempfile

def main():
    root=Path('governs').resolve()
    original=Path(os.environ['RUST_TREE']).resolve()
    target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
    report={'compiler':os.environ.get('K_PIN') or os.environ['LASER_PIN'],'rust':os.environ['EXACT3_PIN']}
    gate=target/'xcli/integration.lock'
    gate.parent.mkdir(exist_ok=True,parents=True)
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp, gate.open('a') as handle:
        w=Path(tmp)
        def run(*args,cwd=w):
            return subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE,check=True).stdout
        run(sys.executable,'-B',root/'oracle/join.py',w/'all.lsrk',root)
        build=json.loads(run(os.environ['LASER'],'build','all.lsrk','--release','--lean',
                             '--emit-abi','abi','--static-lib','liball.a','--json'))
        assert build['ok'] and build['verification_mode']=='lean4'
        report.update(approved=build['lean_approved'],residual=build['lean_total']-build['lean_approved'])
        print(report,flush=True)
        fcntl.flock(handle,fcntl.LOCK_EX)
        dest=w/'repo'
        shutil.copytree(original,dest,symlinks=True,ignore=lambda d,_:{'.git','target'} if Path(d)==original else set())
        # The shared Cargo target can still hold the other adapter’s newer build script.
        sys.path.insert(0,"oracle")
        from integration import refresh_stock
        refresh_stock(original,dest)
        os.environ.update(WORK_DIR=str(w),CARGO_NET_OFFLINE='true',CARGO_PROFILE_DEV_DEBUG='0',
                          EXACT3_FEEDBACK_CONFIG_DIR=str(w/'config'),RUST_TEST_THREADS='2')
        for var in ['EXACT_BLESS','GV_R9','XCLI_BUILD']:
            os.environ.pop(var,None)
        run(sys.executable,'-B',root/'oracle/adapter/build.py')
        files=['cli/tests/render.rs','cli/tests/support/mod.rs']
        for name in files:
            assert (dest/name).read_bytes()==(original/name).read_bytes()
        cmd=['cargo','test','--offline','--locked','-p','exact-cli','--test','render']
        # The adapter executable in a shared target can outlive its source
        # tree. Isolate this package's debug build outputs under the lock.
        stale=target/'debug/build/exact-cli'
        if stale.is_dir() and not stale.is_symlink():
            stale.rename(Path(tempfile.mkdtemp(dir=gate.parent,prefix='previous-'))/'exact-cli')
        tests=run(*cmd,cwd=dest)
        print(tests,flush=True)
        report.update(command=' '.join(cmd),cases=sorted(re.findall(r'^test (.+?) \.\.\. ok$',tests,re.M)))
        assert len(report['cases'])==5
        Path('process/governs-evidence.json').write_text(json.dumps(report,indent=2)+'\n')

if __name__=='__main__':main()
