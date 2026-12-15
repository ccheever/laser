"""Observe the focused unmodified Rust tests at their K binding boundary."""
from collections import Counter, defaultdict
from pathlib import Path
import json, os, re, shutil, subprocess

def stage(work,src,orig):
    from integration import install
    implementation={'active.rs','dataset.rs','expr_helpers.rs','expr.rs','expr_script.rs','expr_print.rs','number_rows.rs',
                    'dataset-format.rs','lib.rs','number-retain.js','script_start.txt'}
    src.mkdir(parents=True,exist_ok=True)
    for parent,target,skip in [(orig,src.parent.parent,{'web','target'}),
                               (orig/'web',src.parent,{'src','build.rs'}),
                               (orig/'web/src',src,implementation)]:
        for path in parent.iterdir():
            if path.name not in skip and not (target/path.name).is_symlink():
                (target/path.name).symlink_to(path)
    for name in implementation:
        if (src/name).is_symlink(): (src/name).unlink()
    for name in implementation: assert not (src/name).is_symlink()
    (src.parent.parent/'target').mkdir(exist_ok=True)
    live=Path(os.environ['CARGO_TARGET_DIR'])/'webexpressions'
    shutil.copyfile(live/'libexpressions.a',work/'libexpressions.a')
    source=(live/'expressions.rs').read_text()
    def trace(match):
        return match[0]+'\n    eprintln!("EXPR_CALL {} '+match[1]+'",std::thread::current().name().unwrap_or("-"));'
    (work/'expressions.rs').write_text(re.sub(r'(?m)^pub fn (web_\w+)\([^\n]+\{',trace,source))
    def run(_, *args, **kwargs):
        subprocess.run(args,check=True,**kwargs)
    install(work,run,{})

def verify(d):
    env=dict(os.environ,EXACT_EXPR_CASES=str(d/'cases.json'),
            NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    cmd=[d/'harvest','--nocapture','--test-threads=1','--include-ignored',
         'expr_tests::','dataset::tests::','number_rows::tests::']
    child=subprocess.run(['python3','-B','../oracle/offline.py',*cmd],env=env,
                         stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,cwd=Path.cwd())
    out=child.stdout
    (d/'calls.log').write_text(out)
    observed=defaultdict(Counter)
    for test,fn in re.findall(r'EXPR_CALL (\S+) (web_\w+)',out):
        observed[test][fn]+=1
    print(out[-500:])
    child.check_returncode()
    passed=int(re.search(r'test result: ok. (\d+) passed',out)[1])
    assert passed and observed
    Path('oracle/calls.json').write_text(json.dumps(dict(command='python3 -B oracle/quick.py focused',
        passed=passed,observed=observed),indent=2,sort_keys=True)+'\n')
