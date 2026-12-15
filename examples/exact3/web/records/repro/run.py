"""Reproduce the two outstanding schema differences outside the green subset."""
from pathlib import Path
import os,sys,subprocess,tempfile,shutil,json
sys.path.insert(0,'oracle')
from join import join
folder=Path('repro')
base=join(sorted(Path('.').glob('*.lsrk')))
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as d:
    unit=Path(d)/'visitors.lsrk'
    files=sorted(folder.glob('*.lsrk'))
    unit.write_text(base+'\n'.join(path.read_text() for path in files))
    if '--rust' in sys.argv:
        # Keep the private visitor declarations and reference checks
        # unmodified. The known directory tuple replaces volatile stat data.
        tree=Path(d)/'reference'
        shutil.copytree(os.environ['RUST_TREE'],tree,symlinks=True,
                        ignore=shutil.ignore_patterns('.git','target'))
        src=tree/'web/src'
        with (src/'build_record.rs').open('a') as f:
            f.write(r'''
#[test]
fn web_records_visitors() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("provenance.json"),b"null").unwrap();
    let e = crate::provenance::why(dir.path(),"x").unwrap_err();
    assert_eq!(e,"invalid type: null, expected struct Provenance at line 1 column 4");
    let out = dir.path().canonicalize().unwrap();
    let stamp = directory(&out).unwrap();
    let mut value=serde_json::json!(["tool","app",[0,1,-1,2],{"target":"dest","key":"k","previous_key":null,"steps":[{"name":"publication","status":"rebuilt","inputs":[]}]},{},null,[]]);
    let raw=serde_json::to_vec(&value).unwrap();
    let _:Receipt=serde_json::from_slice(&raw).unwrap();
    value[2]=serde_json::json!(stamp);
    value[3]["target"]=serde_json::json!(out);
    fs::write(sidecar(&out,stamp),serde_json::to_vec(&value).unwrap()).unwrap();
    assert_eq!(why(&out,None,"tool").unwrap().key,"k");
}
''')
        subprocess.run(['cargo','test','--offline','--locked','-p','exact-static-web',
                        '--lib','web_records_visitors'],cwd=tree,check=True)
    result=subprocess.run([os.environ['LASER'],'test',unit,'--json'],capture_output=True,text=True)
    print(result.stdout or result.stderr)
    print('K failed cases:',json.loads(result.stdout)['failed'])
    sys.exit(result.returncode)
