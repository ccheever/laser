"""Drive the actual path-included web-host module and its K replacement."""
from pathlib import Path
import hashlib
import os
import shutil
import struct
import subprocess

base=Path('store/oracle')
entries=('wh_debt','wh_query','wh_entry','wh_share')


def tests(start):
    code=[(base/'ledger.lsrk').read_text()]
    rows=(base/'ledger.txt').read_text().splitlines()
    assert rows and len(rows)%16==0
    for i in range(0,len(rows),16):
        buf=b''.join(struct.pack('<32Q',*map(int,r.split())) for r in rows[i:i+16])
        data=''.join(f'\\x{n:02x}' for n in buf)
        code.append(f'@export_abi\npub fn test_fh_group_{start+i}() -> bool:\n\tfacets fuel\n\treturn fh_replay_ledger(b"{data}")')
    return '\n'.join(code)


def audit(work,run,record):
    target=work/'ledger'
    target.mkdir(exist_ok=True)
    ref=run.reference
    shutil.copyfile(ref/'api/src/lib.rs',target/'api.rs')
    source=(ref/'web/src/lib.rs').read_text()
    i=source.rindex('#[derive',0,source.index('pub struct Pace {'))
    j=source.index('\n}',source.index('impl Pace {'))+2
    (target/'pace.rs').write_text(source[i:j])
    original=(ref/'web-host/src/debt.rs').read_text()
    (target/'original.rs').write_text(original+"""
impl Debt {
    pub fn words(&self) -> [u64;14] {
        [self.owed,self.waited,self.resting as u64,self.rate,self.pressed,self.share,
         self.stopped as u64,self.flight as u64,self.ahead,self.float,self.seen.added,
         self.seen.shared,self.seen.maintained,self.seen.held]
    }
}
""")
    adapter=(base/'adapter/ledger.rs').read_text()
    (target/'candidate.rs').write_text('use crate::fh_k;\n'+adapter+
        '\nimpl Debt { pub fn words(&self) -> [u64;14] { self.0 } }\n')
    shutil.copyfile(base/'ledger.rs',target/'main.rs')
    text=(work/'host.rs').read_text()
    for name in entries:
        i=text.index('{',text.index('pub fn '+name+'('))+1
        j=text.index('    Ok(out_ret)',i)
        early=f'if fault("skip-{name}") {{return Ok(0);}}'
        edit={'wh_debt':'d[0]=!d[0];','wh_entry':'totals[0]=!totals[0];'}.get(name,'out_ret=!out_ret;')
        text=text[:i]+early+text[i:j]+f'if fault("spoil-{name}") {{ {edit} }}\n'+text[j:]
    text+="""
fn fault(tag:&str)->bool {
    static FAULT:std::sync::OnceLock<String>=std::sync::OnceLock::new();
    FAULT.get_or_init(||std::env::args().nth(1).unwrap_or_default())==tag
}
"""
    (target/'fh_k.rs').write_text(text.replace('if fault("','if crate::fh_k::fault("'))
    run.run('rung2','rustc','--edition=2021','-O','main.rs','-Lnative=..','-lstatic=fh','-o','ledger',cwd=target)
    rows=run.run('rung2',target/'ledger',cwd=target).splitlines()
    steps,batches=map(int,rows.pop().split())
    assert steps>=1_000_000 and steps==16*batches
    fixed='\n'.join(rows)+'\n'
    if record:(base/'ledger.txt').write_text(fixed)
    assert fixed==(base/'ledger.txt').read_text() and rows
    refused=[]
    for name in entries:
        for prefix in ('skip-','spoil-'):
            tag=prefix+name
            result=subprocess.run([target/'ledger',tag],cwd=target,capture_output=True,text=True,timeout=60)
            assert result.returncode and 'ledger differs' in result.stderr,(tag,result.stderr)
            refused.append(tag)
    run.evidence['rung2']['ledger']=dict(steps=steps,batches=batches,snapshots=len(rows),
        sha256=hashlib.sha256(fixed.encode()).hexdigest(),rejected=refused)
    print('Ledger',steps,'steps',batches,'batches',len(rows),'snapshots',len(refused),'controls',flush=True)


def instrument(text):
    for name in entries:
        j=text.index('    Ok(out_ret)',text.index('pub fn '+name+'('))
        op='op' if name in ('wh_debt','wh_query') else '0u32'
        text=text[:j]+f'''
    thread_local! {{ static OPS:std::cell::Cell<u32>=const {{std::cell::Cell::new(0)}}; }}
    let bit=1u32 << {op};
    if OPS.get() & bit == 0 {{
        OPS.set(OPS.get() | bit);
        if let Some(dir)=std::env::var_os("FH_LEDGER_TRACE") {{
            let path=std::path::Path::new(&dir).join(format!("{name}-{{}}",{op}));
            std::fs::write(path,b"ok").unwrap();
        }}
    }}
'''+text[j:]
    return text


def capture(work):
    path=work/'ledger-hits'
    path.mkdir(exist_ok=True)
    for p in path.iterdir():p.unlink()
    os.environ['FH_LEDGER_TRACE']=str(path)


def hits(work):
    observed=sorted(p.name for p in (work/'ledger-hits').iterdir() if p.read_bytes()==b'ok')
    assert set(('wh_debt-1','wh_debt-2','wh_debt-4','wh_debt-5','wh_query-5'))<=set(observed),observed
    return observed


def observe(work,root,run,info):
    # The bound is compiled only under observe in the integration binary.
    case='pace::strict_fill_stays_inside_the_log_bounds'
    out=run.run('rung3','cargo','test','--offline','--locked','--release','-p',
        'exact-store-file-host','--features','observe','--test','files',case,'--','--exact',cwd=root)
    assert 'test '+case+' ... ok' in out
    info['bound_witness']=case
    info['ledger_hits']=hits(work)
