"""Exercise Rust's independent arithmetic and debug build switches."""
import json,os,shutil,subprocess,tempfile
from pathlib import Path

def take(p,a,b):
    s=p.read_text()
    i=s.index(a)
    return s[i:s.index(b,i)]

def check():
    src=Path(os.environ['RUST_TREE'])/'loop/src/hourly'
    work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'artifacts'
    draft=Path('oracle/overflow/probe.rs').read_text()
    draft=draft.replace('// RUST_COUNT',take(src/'artifacts/evidence.rs','fn libtest_count_line','pub(crate) fn refuse_empty_tests').replace('fn libtest_count(', 'fn rust_count('))
    draft=draft.replace('// K_COUNT',take(Path('oracle/adapter/evidence.rs'),'pub(crate) fn libtest_count','pub(crate) fn chained_bun_steps'))
    draft=draft.replace('// FOLD',take(Path('oracle/adapter/lifetime.rs'),'fn artifact_output','fn artifact_effect'))
    draft=draft.replace('// RUST_FOLD',take(src/'artifacts.rs','            total.elapsed_ms += output.elapsed_ms;', '            total.log.push_str(header);'))
    output=[]
    with tempfile.TemporaryDirectory(dir=work) as d:
        d=Path(d)
        shutil.copyfile(work/'abi/artifacts.rs',d/'art_abi.rs')
        (d/'main.rs').write_text(draft)
        for debug in ['no','yes']:
            for checks in ['no','yes']:
                args=['rustc','--edition=2021','-O','-Awarnings','-Cdebug-assertions='+debug,'-Coverflow-checks='+checks,'main.rs','-L',work,'-lstatic=art']
                subprocess.run(args,cwd=d,check=True)
                subprocess.run(['./main',checks],cwd=d,check=True)
                output.append(dict(debug=debug,overflow=checks,count=4,fold=4))
    return output

if __name__=='__main__':
    values=check()
    log=Path('evidence.json')
    report=json.loads(log.read_text())
    report['rung2']['arithmetic']=dict(command='python3 -B oracle/overflow/check.py',settings=values)
    log.write_text(json.dumps(report,indent=2)+'\n')
    print('Arithmetic settings',len(values))
