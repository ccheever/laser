from pathlib import Path
import os,sys,shutil,subprocess,gzip,re
from join import assemble
from vectors import diagnostics, replay_tests, read

def stage(work,folder):
    d=work/folder
    d.mkdir(exist_ok=True)
    files=Path('order').read_text().split()
    prelude=assemble(d,[])
    for f in files: shutil.copyfile(f,d/f)
    (d/'header').write_text(prelude)
    (d/'order').write_text(' '.join(files))
    cases=read(gzip.decompress(Path('oracle/vectors.jsonl.gz').read_bytes()))
    cases.extend(diagnostics())
    (d/'tests').write_text(replay_tests(cases))
    if folder.startswith('audit'):
        # Use the same test bodies as laser test. Two fixed output buffers in
        # a single replay need more stack than the production Wasm exports.
        text=(d/'tests').read_text()
        names=re.findall(r'pub fn (test_cli_\w+)\(',text)
        assert len(names)==text.count('pub fn test_') and names
        with (d/'tests').open('a') as stream:
            stream.write('\n@export_abi\npub fn cli_emit_trials() -> u32:\n\tfacets fuel\n')
            for i,name in enumerate(names,1):
                stream.write(f'\tif not {name}(): return {i}\n')
            stream.write('\treturn 0\n')
        shutil.copyfile('oracle/mutant.js',d/'mutant.js')
    return d,files

if __name__=='__main__':
    work=Path(os.environ['CARGO_TARGET_DIR']).parent/'emit'
    d,files=stage(work,'audit_retry' if sys.argv[1:] else 'audit')
    if sys.argv[1:]: files=sys.argv[1:]
    cmd='if [ -n "${EMIT_SHELL_INIT:-}" ]; then . "$EMIT_SHELL_INIT"; fi; cat header $(cat order) tests > trial.lsrk && "$LASER" build trial.lsrk --lean --dev --target=wasm32 --wasm-ld-arg=-zstack-size=262144 --wasm-export laser_cli_emit_trials -o trial.wasm && node mutant.js'
    for f in files:
        if f in ('declarations.lsrk','escapes.lsrk'): continue
        dest=work/(f+'.tsv')
        dest.unlink(missing_ok=True)
        args=['kmutate',f,'--root','.','--max','10','--seed','7','--run',cmd,'--out',str(dest)]
        print(' '.join(args),flush=True)
        stalled=work/(f+'.stalls')
        stalled.unlink(missing_ok=True)
        env=dict(os.environ, EMIT_TRIAL_FILE=f, EMIT_TRIAL_ORIGINAL=str(d/f),
                 EMIT_TRIAL_LOG=str(stalled))
        result=subprocess.run(args,cwd=d,env=env)
        print(f,result.returncode,flush=True)
        if result.returncode not in (0,1) or not dest.exists(): raise RuntimeError(f)
