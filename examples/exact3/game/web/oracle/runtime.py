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
    # Change successful results *after* the ABI status check. Some calls
    # communicate via edits alone, so perturb the actual output loan.
    def successful(m):
        name,kind=m[1],m[2]
        edit={'bool':'out_ret = !out_ret;', 'WebFrame':'out_ret.staged ^= 1;',
              'WebOutput':'out_ret.length ^= 1;', 'WebEvent':'out_ret.error = 1;'
             }.get(kind,'out_ret ^= 1;')
        if 'dst: &mut [u8]' in m[0] and name not in ('gw_reader','gw_sink'):
            edit='if let Some(b)=dst.first_mut(){ *b ^= 1; }'
        if name[3:] in 'reload hook live clock device input batch bindings demo effect table world warmup registry visit drive start page'.split():
            edit='out_ret = 254;'
        edit={
            'gw_seek':'out_ret = 0;',
            'gw_visit':'out_ret = 0;',
            'gw_marker':'out_ret = 0;',
            'gw_maps':'out_ret = 3;',
            'gw_look':'out_ret = 3;',
            'gw_lines':'out_ret = u32::MAX;',
            'gw_compare':'out_ret = 1;',
            'gw_segment':'out_ret = 3;',
            'gw_header':'out_ret = 2;',
            'gw_piece':'if let Some(b)=dst.get_mut(1){*b ^= 1;}',
            'gw_prepare':'if let Some(i)=order.first_mut() { *i = u32::MAX; }',
            'gw_actions':'if out_ret >= 3 && out_ret != u32::MAX { triples[0] ^= 1; }',
            'gw_time':'out_ret = !out_ret;',
            'gw_reserve':'out_ret = 1024;',
            'gw_stamp':'out_ret = f64::NAN.to_bits();',
            'gw_consume':'out_ret = 0;',
            'gw_budget':'out_ret = 0;',
            'gw_extent':'out_ret = 4294967296;',
            'gw_reload_room':'out_ret = 0;',
            'gw_store':'if let Some(r)=rows.last_mut() { r.kind ^= 1; }',
            'gw_room':'out_ret = 0;',
        }.get(name,edit)
        return m[0]+'''
    #[cfg(not(target_arch="wasm32"))]
    if std::env::var("WEB_CHANGE_K").as_deref()==Ok("'''+name+'''") {
        std::fs::write(std::env::var_os("WEB_SKIPPED").unwrap(),"'''+name+'''").unwrap();
        '''+edit+'''
    }
'''
    src,changed=re.subn(r'^pub fn (gw_\w+)\(.*?\) -> Result<(\w+), LaserError> \{[^\n]*\n(?:(?!^\}).)*?LaserError::from_status\(st\)\?;',successful,src,flags=re.M|re.S)
    assert changed==count,(changed,count)
    os.environ.pop('WEB_CHANGE_K',None)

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
    internal={'gw_index','gw_claim','gw_name','gw_prefix','gw_receipt','gw_scope','gw_admit','gw_order','gw_stage','gw_delivery','gw_dispatch','gw_buttons','gw_control','gw_physical','gw_packet','gw_reject','gw_commit','gw_row','gw_visible','gw_abi_len'}
    release={'gw_message_slot','gw_message_code'}
    assert calls==exported-internal-release,sorted(calls^(exported-internal-release))
    # Replay the same successful binary, arguments and working directory.
    # A missing call must fail a test or change deterministic example output.
    skipped=work/'skipped'
    log=work/'skip-calls.txt'
    log.write_text('')
    env=dict(os.environ,WEB_CALLS=str(log),WEB_SKIPPED=str(skipped))
    baseline={}
    # The player-0 row becomes player 1. The game must release right
    # exactly as the stock player-1 control does. A panic cannot pass.
    (cwd,binary,arg),=[c for c in callers['gw_actions'] if len(c)==3 and c[-1]=='0' and Path(c[1]).name=='edges']
    skipped.unlink(missing_ok=True)
    predicted=subprocess.run([binary,arg],cwd=cwd,env=dict(env,WEB_CHANGE_K='gw_actions'),
                             capture_output=True,check=True)
    assert skipped.read_text()=='gw_actions'
    assert predicted.stdout==(work/'player1').read_bytes()!=(work/'player0').read_bytes()
    results={}
    for flag in ('WEB_CHANGE_K','WEB_SKIP_K'):
        refused=[]
        for name in sorted(calls):
            for caller in sorted(callers[name],key=lambda c: (Path(c[1]).name not in ("trace","edges"), c)):
                cwd,*argv=caller
                assert Path(os.environ["CARGO_TARGET_DIR"]).resolve() in Path(argv[0]).resolve().parents
                if caller not in baseline:
                    good=subprocess.run(argv,cwd=cwd,env=env,capture_output=True,check=True)
                    baseline[caller]=good.stdout
                skipped.unlink(missing_ok=True)
                bad=subprocess.run(argv,cwd=cwd,env=dict(env,**{flag:name}),capture_output=True,timeout=60)
                if not skipped.exists(): continue
                assert skipped.read_text()==name
                # Ignore nondeterministic test-runner timing and ordering.
                example=Path(argv[0]).name in ('trace','edges','canvas2d_schema')
                if bad.returncode or (example and bad.stdout!=baseline[caller]):
                    refused.append(name)
                    break
            else:
                print('UNDETECTED',flag,name,flush=True)
        print(flag,len(refused),'refused')
        results[flag]=refused
        assert set(refused)==calls,sorted(calls-set(refused))
    return dict(native_runtime=sorted(calls),outside_native_trace=sorted(exported-calls),
                native_skips_refused=len(refused),action_prediction=predicted.stdout.decode().strip(),successful_changes_refused=results["WEB_CHANGE_K"])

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
