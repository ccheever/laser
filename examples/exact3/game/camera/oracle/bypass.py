"""Inject early returns into scratch bindings and check the affected result."""
import json, os, shutil, subprocess
from pathlib import Path

# This contract is independent of the adapter being tested. Removing a
# call must leave a required probe with no hit, never shorten the list.
ABI = {
    'cam_call': 'step-1',
    'cam_collect': 'step-3',
    'cam_pose': 'pose',
    'cam_rect': 'rect',
    'cam_refusal': 'refusal',
    'cam_message': 'refusal',
    'cam_arguments': 'refusal',
}
PROBES = dict(ABI)
for kind in range(1, 8):
    PROBES[f'step-{kind}'] = f'step-{kind if kind != 7 else 4}'
for op in range(2, 35):
    PROBES[f'op-{op}'] = f'op-{op}'

def instrument(path):
    code = path.read_text()
    for name in ABI:
        pos = code.index('{', code.index('pub fn '+name+'('))+1
        condition = f'skip == "{name}"'
        body = 'return Ok(0)'
        if name == 'cam_call':
            condition += ' || (op==1 && skip==format!("step-{}",state[0]))'
            condition += ' || skip==format!("op-{op}")'
            # A skipped builder leaves the previous state unchanged.
            # Supply legal completion codes so the adapter can continue.
            body = '''if op>=10 { dst.copy_from_slice(state); }
            return Ok(match op {27|28=>20, 32=>1, _=>0})'''
        code = code[:pos]+'''
    if let Ok(skip) = std::env::var("CAM_SKIP") {
        if '''+condition+''' {
            std::fs::write(std::env::var("CAM_HIT").unwrap(), &skip).unwrap();
            '''+body+'''
        }
    }
''' + code[pos:]
    path.write_text(code)

def check(w, game, rustc, common):
    refused = []
    for label, src in [('original', game/'camera/src'), ('replacement', w/'overlay/game/camera/src')]:
        copy = w/('skip-'+label)
        shutil.copytree(src,copy)
        shutil.copy('oracle/entry.rs',copy)
        with (copy/'math.rs').open('a') as f:
            f.write('\n#[path="entry.rs"] mod entry;\n')
        native = []
        variants = ['baseline']
        if label == 'replacement':
            native = ['-Lnative='+str(w),'-lstatic=camera']
            instrument(copy/'abi.rs')
            variants.extend(PROBES)
        binary = copy/'entries'
        rustc(copy/'lib.rs','--crate-name','camera_probe','--test',*common,*native,'-o',binary)
        for variant in variants:
            sample = copy/(variant+'.txt')
            hit = copy/(variant+'.hit')
            env = dict(os.environ, CAM_SAMPLE=str(sample), CAM_HIT=str(hit))
            env.pop('CAM_SKIP',None)
            if variant!='baseline':
                env['CAM_SKIP']=variant
            with (copy/(variant+'.log')).open('w') as log:
                subprocess.run([binary,'camera_entry_observations'],env=env,stdout=log,
                               stderr=subprocess.STDOUT,check=True,timeout=60)
            lines=sample.read_text().splitlines()
            observed=dict(line.split('\t',1) for line in lines)
            assert len(observed)==len(lines) and set(observed)==set(PROBES.values()),variant
            if label=='original':
                expected=observed
            elif variant=='baseline':
                assert observed==expected,[(k,v,observed[k]) for k,v in expected.items() if v!=observed[k]]
            else:
                key=PROBES[variant]
                assert hit.exists() and hit.read_text()==variant,('K call absent',variant)
                assert observed[key]!=expected[key],('K result ignored',variant,key)
                refused.append(variant)
    assert refused==list(PROBES)
    (w/'bypass.json').write_text(json.dumps(refused)+'\n')
    print('refused adapter skips',len(refused),flush=True)
