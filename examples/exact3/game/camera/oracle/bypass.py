"""Inject early returns into scratch bindings. Require a changed observation."""
import json, os, re, shutil, subprocess
from pathlib import Path

def check(w, game, rustc, common):
    variants = []
    for label, src in [('original', game/'camera/src'), ('replacement', w/'overlay/game/camera/src')]:
        copy = w/('skip-'+label)
        shutil.copytree(src,copy)
        shutil.copy('oracle/entry.rs',copy)
        with (copy/'math.rs').open('a') as f:
            f.write('\n#[path="entry.rs"] mod entry;\n')
        native = []
        if label == 'replacement':
            native = ['-Lnative='+str(w),'-lstatic=camera']
            # Replace a call at the Rust FFI boundary. The early return
            # never invokes K or writes destination words.
            p = copy/'abi.rs'
            code = p.read_text()
            names = sorted(set(re.findall(r'ffi::(cam_\w+)\(', '\n'.join(
                path.read_text() for path in Path('oracle/adapter').glob('*.rs')))))
            for name in names:
                pos = code.index('{',code.index('pub fn '+name+'('))+1
                variants.append(name)
                condition = f'skip == "{name}"'
                if name == 'cam_call':
                    variants.extend('step-'+str(kind) for kind in range(1,8))
                    condition += ' || (op==1 && skip==format!("step-{}",state[0]))'
                code = code[:pos]+'''
    if let Ok(skip) = std::env::var("CAM_SKIP") {
        if '''+condition+''' {
            std::fs::write(std::env::var("CAM_HIT").unwrap(), &skip).unwrap();
            return Ok(0)
        }
    }
'''+code[pos:]
            p.write_text(code)
        binary = copy/'entries'
        rustc(copy/'lib.rs','--crate-name','camera_probe','--test',*common,*native,'-o',binary)
        for variant in ['baseline',*variants]:
            sample = copy/(variant+'.txt')
            hit = copy/(variant+'.hit')
            env = dict(os.environ, CAM_SAMPLE=str(sample), CAM_HIT=str(hit))
            env.pop('CAM_SKIP',None)
            if variant!='baseline':
                env['CAM_SKIP']=variant
            with (copy/(variant+'.log')).open('w') as log:
                subprocess.run([binary,'camera_entry_observations'],env=env,stdout=log,
                               stderr=subprocess.STDOUT,check=True,timeout=60)
            observed=sample.read_bytes()
            if label=='original':
                expected=observed
                assert len(expected.splitlines())==9 and b'None' not in expected
            elif variant=='baseline':
                assert observed==expected,'adapter response differs from the original'
            else:
                assert hit.read_text()==variant and observed!=expected,variant
    assert variants
    (w/'bypass.json').write_text(json.dumps(variants)+'\n')
    print('refused adapter skips',len(variants),flush=True)
