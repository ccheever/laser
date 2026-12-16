"""Measure direct native calls and reject a bypass of each observed K entry."""
from pathlib import Path
import os, re, subprocess

def observe(work):
    # Only the scratch binding gets probes, after the constant generator ran.
    path=work/'abi/web.rs'
    calls=work/'native-calls.txt'
    calls.write_text('')
    os.environ['WEB_CALLS']=str(calls)
    os.environ.pop('WEB_SKIP_K',None)
    def insert(match):
        name=match[1]
        return match[0]+r'''
    #[cfg(not(target_arch="wasm32"))]
    {
        use std::{env,io::Write};
        static FIRST: std::sync::Once = std::sync::Once::new();
        const NAME: &str = "'''+name+r'''";
        FIRST.call_once(|| {
            let path=env::var_os("WEB_CALLS").unwrap();
            let mut file=std::fs::OpenOptions::new().append(true).open(path).unwrap();
            let mut row=vec![NAME.to_string(),env::current_dir().unwrap().display().to_string(),
                             env::current_exe().unwrap().display().to_string()];
            row.extend(env::args().skip(1));
            file.write_all((row.join("\t")+"\n").as_bytes()).unwrap();
        });
        if env::var("WEB_SKIP_K").as_deref()==Ok(NAME) {
            std::fs::write(env::var_os("WEB_SKIPPED").unwrap(),NAME).unwrap();
            return Err(LaserError::ContractViolation);
        }
    }'''
    src,count=re.subn(r'^pub fn (gw_\w+)\(.*?\{\s*$',insert,path.read_text(),flags=re.M)
    assert count>0
    bound=work/'observed.rs'
    bound.write_text(src)
    return bound

def report(work,source):
    callers={}
    for line in (work/'native-calls.txt').read_text().splitlines():
        name,cwd,*argv=line.split('\t')
        callers.setdefault(name,set()).add((cwd,*argv))
    calls=set(callers)
    exported=set(re.findall(r'@export_abi\npub fn (gw_\w+)\(',source))
    internal={'gw_claim','gw_name','gw_prefix','gw_receipt','gw_scope','gw_admit','gw_order','gw_stage','gw_delivery','gw_dispatch','gw_buttons','gw_control','gw_physical','gw_packet','gw_reject','gw_commit','gw_row','gw_visible','gw_abi_len'}
    release={'gw_message_slot','gw_message_code'}
    assert calls==exported-internal-release,sorted(calls^(exported-internal-release))
    # Replay the same successful binary, arguments and working directory.
    # A missing call must fail a test or change deterministic example output.
    skipped=work/'skipped'
    log=work/'skip-calls.txt'
    log.write_text('')
    env=dict(os.environ,WEB_CALLS=str(log),WEB_SKIPPED=str(skipped))
    baseline={}
    refused=[]
    for name in sorted(calls):
        for caller in sorted(callers[name]):
            cwd,*argv=caller
            assert Path(os.environ["CARGO_TARGET_DIR"]).resolve() in Path(argv[0]).resolve().parents
            if caller not in baseline:
                good=subprocess.run(argv,cwd=cwd,env=env,capture_output=True,check=True)
                baseline[caller]=good.stdout
            skipped.unlink(missing_ok=True)
            bad=subprocess.run(argv,cwd=cwd,env=dict(env,WEB_SKIP_K=name),capture_output=True,timeout=60)
            if not skipped.exists(): continue
            assert skipped.read_text()==name
            # Ignore nondeterministic test-runner timing and ordering.
            example=Path(argv[0]).name in ('trace','edges','canvas2d_schema')
            if bad.returncode or (example and bad.stdout!=baseline[caller]):
                refused.append(name)
                break
        else:
            raise AssertionError(f'No caller detected skipped binding {name}')
    print(len(refused),'native binding skips refused')
    return dict(native_runtime=sorted(calls),outside_native_trace=sorted(exported-calls),
                native_skips_refused=len(refused))

def coverage(root, reference):
    import csv
    from pathlib import Path
    with open('coverage.csv', newline='') as stream:
        rows=list(csv.DictReader(stream))
    files={r["rust_path"] for r in rows}
    assert len(files)==len(rows)
    for row in rows:
        path=reference/row["rust_path"]
        assert path.read_bytes().count(b'\n')==int(row['rust_lines']),path
        if row['kind']=='test':
            assert row['status']=='replayed'
        assert all(Path(k).is_file() for k in row['k_paths'].split())
    # Sibling groups are independent. Compare paths when running in a full tree.
    for table in root.rglob('coverage.csv'):
        if table.resolve()==Path("coverage.csv").resolve(): continue
        with table.open(newline='') as stream:
            for row in csv.DictReader(stream):
                assert row.get("rust_path") not in files,(table,row)
    return dict(files=len(rows),lines=sum(int(r['rust_lines']) for r in rows))
