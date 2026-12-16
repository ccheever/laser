import json, os, re, shutil, subprocess
from pathlib import Path

def controls(work,report):
    binding=(work/'abi/symbols.rs').read_text()
    names=re.findall(r'^pub fn cli_(\w+)\(p: &\[u8\], dst: &mut \[u8\]\)',binding,re.M)
    assert names and sorted(names)==sorted(report['by_entry'])
    cases=json.loads((work/'cases.json').read_text())
    project=Path('oracle/adapter/live.rs').read_text().split('impl Graph')[0]
    # Both faults return the original unmodified Rust answer on the same input.
    # The first omits the call. The second discards an actual K response.
    before='let data = p.finish();'
    after='return String::from_utf8(dst).unwrap();'
    assert project.count(before)==project.count(after)==1
    def fault(mode):
        return 'if std::env::args().nth(1).unwrap()=="'+mode+'" { return std::fs::read_to_string("control.out").unwrap(); }\n'
    seeded=project.replace(before,fault("skip")+before).replace(after,fault("replace")+after)
    shutil.copyfile('oracle/control.rs',work/'control.rs')
    rows=[]
    for name in names:
        data,rust=next((p,s) for k,p,s in cases if k==name and s and s.isascii())
        (work/'control.in').write_bytes(bytes(data))
        (work/'control.out').write_bytes(rust.encode())
        (work/'fault_entry.rs').write_text(seeded+'\nuse cli_k::cli_'+name+' as entry;\n'+"""
fn changed(p:&[u8], dst:&mut [u8])->Result<i64,cli_k::LaserError>{
    let n=entry(p,dst)?;
    if n>0 { dst[0]=if dst[0]==b'!' { b'?' } else { b'!' }; }
    Ok(n)
}
""")
        cmd=['rustc','--edition=2021','-Awarnings','-L','native=.','-lstatic=symbols','control.rs','-o','control']
        subprocess.run(cmd,cwd=work,env={**os.environ,'ENTRY':name},check=True)
        subprocess.run(['./control','normal'],cwd=work,check=True)
        for mode in ('skip','replace'):
            run=subprocess.run(['./control',mode],cwd=work,capture_output=True,text=True)
            assert run.returncode==41 and run.stderr.strip()==f'response bypass: {name} {mode}',run.stderr
            rows.append([name,mode,run.returncode])
    report['rungs']['2'].append(dict(command=' '.join(cmd),builds=len(names),refused=rows))
    report.update(control_checks=len(rows),entry_points=names)
