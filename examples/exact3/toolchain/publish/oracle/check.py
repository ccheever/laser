"""Read stock results, replay observed operation transcripts and test K-only state."""
import os,sys,json,hashlib,shutil,re,subprocess,shlex,platform,tempfile
from pathlib import Path

root=Path.cwd()
src=root/'publish'
oracle=src/'oracle'
sys.path.insert(0,str(root/'oracle'))
from source import assemble
from sdk import sdk
target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
work=target/'xtc/publish'
mode=sys.argv[1] if len(sys.argv)>1 else 'full'
assert mode in ('build','harvest','full','mutate','replay')
if mode=='mutate':
    temp=tempfile.TemporaryDirectory(dir=work/'tmp')
    work=Path(temp.name)
laser=os.environ['LASER']
if sys.platform=='darwin':
    s=os.getenv('XTC_SDK') or sdk()
    if s:os.environ['SDKROOT']=str(s)
    print('publish SDK',Path(s).name if s else 'default',flush=True)
source=assemble(root,work,{'publish'})
sha=lambda b:hashlib.sha256(b).hexdigest()
report={'modules':{f:sha((work/f).read_bytes()) for f in sorted(set(re.findall(r'from "([^"]+)" import',source)))},'host':platform.platform(),'compiler':os.environ['K_PIN'],'rust':os.environ['EXACT3_PIN'],
        'source_sha256':sha(source.encode()),'rungs':{str(i):{'commands':[]} for i in range(1,4)}}
def run(rung,args,refuse=False,directory=work,record=report['rungs']):
    args=list(map(str,args))
    result=subprocess.run(args,cwd=directory,capture_output=True,text=True)
    entry={'command':shlex.join(args),'exit':result.returncode}
    record[str(rung)]['commands'].append(entry)
    log=result.stdout+result.stderr
    if refuse and result.returncode and re.search(r'Error: publish assertion [1-9][0-9]*', log):
        entry['expected']=re.search(r'Error: (publish assertion [1-9][0-9]*)',log)[1]
    elif result.returncode or refuse:
        raise RuntimeError(entry['command']+'\n'+log[-2100:])
    return log

from emit import check_case


def harvest():
    tree=Path(os.environ['RUST_TREE']).resolve()
    from extract import extract,stage_sources
    stage_sources(tree/'toolchain/src',oracle,work)
    (work/'reference.rs').write_text(extract(tree/'toolchain/src'))
    shutil.copyfile(tree/'toolchain/src/origin.rs',work/'live_original.rs')
    publish=(tree/'toolchain/src/publish.rs').read_text()
    start=publish.index('    fn record_path(&self,')
    (work/'record_method.rs').write_text('impl Signer {\n'+publish[start:publish.index('\n    }',start)+6]+'\n}\n')
    catalog=(tree/'toolchain/src/catalog.rs').read_text()
    i=catalog.index('pub struct PreparedCatalog {')
    j=catalog.index('impl PreparedCatalog {',i)
    (work/'reference_pages.rs').write_text(catalog[i:catalog.index('\n}',j)+2]+'\n')
    i=publish.index('    let current_hash = digest(current_record);')
    j=publish.index('    let rows = catalog::derive_rows(',i)
    k=publish.index('        if h.record_sha256 == current_hash',j)
    end=publish.index('\n    })?;',k)
    (work/'reference_reader.rs').write_text(
        'fn original(signer:&Signer,h:&Head,current_record:&[u8])->Result<Vec<u8>>{\n'+
        publish[i:j]+publish[k:end]+'\n}\n')
    i=publish.index('struct Signer {')
    j=publish.index('fn load_signer(')
    (work/'reference_signer.rs').write_text('#[derive(Debug,PartialEq)]\n'+
        publish[i:publish.index('\n}',i)+2]+'\n'+publish[j:publish.index('\n}',j)+2]+'\n')
    backup=(tree/'toolchain/src/backup.rs').read_text()
    i=backup.index('        let directory = self.receipt.parent()')
    prefix=('impl Backup { fn original(&self,signer:&Signer,receipt:[u8;RECEIPT_BYTES],'
            'trust_receipt:Option<[u8;TRUST_RECEIPT_BYTES]>,failed:impl Fn()->exact_toolchain::Refusal)->Result<()>{\n')
    (work/'reference_receipts.rs').write_text(prefix+backup[i:])
    trust=(tree/'toolchain/src/trust_ledger.rs').read_text()
    i=trust.index('pub(super) struct TrustLedger')
    j=trust.index('fn sign_signer_floor(',i)
    (work/'reference_trustledger.rs').write_text(trust[i:j])
    ledger=(tree/'toolchain/src/ledger.rs').read_text()
    i=ledger.index('    pub(super) fn append(')
    j=publish.index('    fn settle(&self,')
    (work/'reference_durable.rs').write_text(
        'struct Durable;\nimpl Ledger {\n'+ledger[i:ledger.index('\n}',i)+2]+
        '\nimpl Signer {\n'+publish[j:publish.index('\n}',j)+2]+
        '\npub(super) fn run(append:bool,s:&Signer,p:&Path,mut ledger:Ledger,h:&[u8])->Result<()>{'
        'if append { ledger.append(&s.path,&File,h) } else { s.settle(p) }.map(|_|()) }\n')
    i=ledger.index('    pub(super) fn recorded(')
    j=ledger.index('        self.bytes.extend_from_slice(head);')
    (work/'reference_headlog.rs').write_text(
        'impl Ledger {\n'+ledger[i:ledger.index('\n    }',i)+6]+
        '\nfn original_extend(&mut self,head:&[u8]){\n'+
        ledger[j:ledger.index('        observe("write"',j)]+'}\n}\n')
    i=publish.index("impl<'a> Pending<'a> {")
    (work/'reference_held.rs').write_text(publish[i:publish.index('\n    }',i)+6]+'\n}\n')
    j=publish.index('    fn install(self, directory: &File, shown: &str)')
    (work/'reference_staged.rs').write_text("impl Pending<'_> {\n"+publish[j:publish.index('\n}',j)+2]+'\n')
    for name in ('check_staged.rs','staged_driver.rs','check_held.rs','held_driver.rs','check_headlog.rs','headlog_driver.rs','check_durable.rs','durable_driver.rs','check_trustledger.rs','trustledger_driver.rs','receipt_driver.rs','check_install.rs','check_signer.rs','signer_driver.rs','check_reader.rs','check_pages.rs','pages_driver.rs','check_record.rs','backup_cases.rs','legs.rs','legs_driver.rs','live_stage.rs','origin_driver.rs','main.rs','driver.rs','generated.rs','receipts.rs','stage_cases.rs','stage_host.rs','Cargo.lock'):
        shutil.copyfile(oracle/name,work/name)
    (work/'Cargo.toml').write_text((oracle/'Cargo.toml').read_text().replace('reference/',str(tree)+'/'))
    report['rustc']=run(2,['rustc','--version']).strip()
    run(2,['cargo','rustc','--jobs','1','--offline','--locked','--release','--','-L',work,'-l','static=publish'])
    exe=target/'release/xtc-publish-oracle'
    live=run(2,[exe,'live-stage']).strip()
    pairs=int(re.fullmatch(r'(\d+) live origin pairs',live)[1])
    assert pairs==16
    report['rungs']['2']['live_stage']=pairs
    print(live,flush=True)
    controls=[]
    for kind in ('clean','skip','replace'):
        for binding in ('step','name','text'):
            label=kind+'-'+binding
            child=subprocess.run([exe,'stage-control'],cwd=work,capture_output=True,text=True,
                                 env=dict(os.environ,XTC_STAGE_CONTROL=label))
            entry=dict(command='XTC_STAGE_CONTROL='+label+' '+str(exe)+' stage-control',exit=child.returncode)
            report['rungs']['2']['commands'].append(entry)
            if kind=='clean':
                assert not child.returncode,child.stderr[-800:]
            else:
                expected={'step':'fault_stage.rs:', 'name':'stage_host.rs:', 'text':'stage_host.rs:'}[binding]
                assert child.returncode and expected in child.stderr and 'assertion' in child.stderr,child.stderr[-800:]
                entry['control']='wrong operation or argument'
                controls.append(label)
    report['rungs']['2']['stage_controls']=controls
    print(len(controls),'omitted or altered stage calls rejected',flush=True)
    results=[json.loads(row) for row in run(2,[exe,'generated']).splitlines()]
    assert [r['kind'] for r in results]==['sequence','line','accept','age','freshness','action','floor','hex','command','backup','name','clock','receipt','stage','backed','ack','legs','record_path','pages','reader','signer','install','trustledger','durable','headlog','held','staged']
    assert all(r['ok']+r['refused']>=1_000_000 for r in results)
    report['rungs']['2']['generated']=results
    print(sum(r['ok']+r['refused'] for r in results),'generated publish comparisons',flush=True)
    return run(2,[exe]).encode()

def trial(rows,only=None):
    tests=['test_xtc_publish_private']
    body='\n'+(oracle/'replay.lsrk').read_text()
    for i,row in enumerate(rows):
        if only is not None and i+2!=only:continue
        name=f'test_publish_{i}'
        body+=f'\npub fn {name}() -> bool:\n\tfacets no_gc, fuel\n\t{check_case(row)}\n'
        tests.append(name)
    body+='\n@export_abi\npub fn xtc_publish_tests() -> u32:\n\tfacets no_gc, fuel\n'
    if only is not None:
        return body+f'\tif not {tests[-1]}(): return {only}\n\treturn 0\n'
    for i,name in enumerate(tests):
        body+=f'\tif not {name}(): return {i+1}\n'
    return body+'\treturn 0\n'

def wasm(code,refuse=False,directory=work,record=report['rungs']):
    (directory/'cases.lsrk').write_text(code)
    (directory/'run.js').write_text("""const {exports:m}=new WebAssembly.Instance(new WebAssembly.Module(require('fs').readFileSync('cases.wasm')))
m.memory.grow(1)
const p=m.__heap_base.value
const st=m.laser_xtc_publish_tests(p)
if(st)throw Error('trap '+st)
const failed=new DataView(m.memory.buffer).getUint32(p,true)
if(failed)throw Error('publish assertion '+failed)
""")
    run(1,[laser,'build','cases.lsrk','--release','--lean','--target=wasm32','--wasm-ld-arg=-zstack-size=131072','-o','cases.wasm'],False,directory,record)
    run(2,['node','run.js'],refuse,directory,record)

def check():
    global source
    if mode not in ('mutate','replay'):
        run(1,[laser,'verify','xtc.lsrk','--lean'])
        log=run(1,[laser,'build','xtc.lsrk','--release','--lean','--static-lib','libpublish.a','--emit-abi','.'])
        a,n=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
        report['rungs']['1'].update(approved=a,residual=n-a)
        print('publish Lean',a,n-a,'residual',flush=True)
        if mode=='build':return
        run(2,[root/'shared/checkpoint/check.sh'])
        report['checkpoint_sha256']=sha((root/'shared/checkpoint/evidence.json').read_bytes())
        run(2,[root/'shared/paths/check.sh'])
        report['paths_sha256']=sha((root/'shared/paths/evidence.json').read_bytes())
        run(2,[root/'shared/pages/check.sh'])
        report['pages_sha256']=sha((root/'shared/pages/evidence.json').read_bytes())
        run(2,[root/'shared/reader/check.sh'])
        report['reader_sha256']=sha((root/'shared/reader/evidence.json').read_bytes())
        run(2,[root/'shared/signer/check.sh'])
        report['signer_sha256']=sha((root/'shared/signer/evidence.json').read_bytes())
        run(2,[root/'shared/backup/check.sh'])
        report['backup_sha256']=sha((root/'shared/backup/evidence.json').read_bytes())
        run(2,[root/'shared/trustledger/check.sh'])
        report['trustledger_sha256']=sha((root/'shared/trustledger/evidence.json').read_bytes())
        run(2,[root/'shared/durable/check.sh'])
        report['durable_sha256']=sha((root/'shared/durable/evidence.json').read_bytes())
        run(2,[root/'shared/headlog/check.sh'])
        report['headlog_sha256']=sha((root/'shared/headlog/evidence.json').read_bytes())
        run(2,[root/'shared/held/check.sh'])
        report['held_sha256']=sha((root/'shared/held/evidence.json').read_bytes())
        run(2,[root/'shared/staged/check.sh'])
        report['staged_sha256']=sha((root/'shared/staged/evidence.json').read_bytes())
        data=harvest()
        if mode=='harvest':
            (oracle/'vectors.jsonl').write_bytes(data)
            return
        assert data==(oracle/'vectors.jsonl').read_bytes(),'publish transcript changed'
    raw=(oracle/'vectors.jsonl').read_bytes()
    rows=[json.loads(line) for line in raw.splitlines()]
    body=trial(rows)
    if mode=='mutate':
        wasm(source+body)
        return
    counts=report['rungs']['2']
    counts.update(vectors=len(rows),private_tests=1,sha256=sha(raw))
    (work/'cases.lsrk').write_text(source+body)
    log=run(2,[laser,'test','cases.lsrk','--pilot-fuel','50000000'])
    assert f'{len(rows)+1}/{len(rows)+1} passed' in log,log[-500:]
    counts['three_arm']=len(rows)
    print('publish three arms',len(rows),'and one private protocol test',flush=True)
    if shutil.which('node') and shutil.which('wasm-ld'):
        wasm(source+body)
        counts['wasm32']=len(rows)
    else:
        counts['wasm_skip']='missing node or wasm-ld'
        if mode=='full':raise RuntimeError('Wasm mutation runner unavailable')
    if mode=='replay':return
    from mutations import compare_seeds
    compare_seeds(oracle, work, source, raw, body,
                  lambda n: trial(rows, only=n), wasm, report['rungs'])
    print('publish refused',counts['refused'],'mutations',flush=True)
    report['rungs']['3']['status']='see the combined overlay'
try:
    check()
    report['passed']=True
except BaseException as exc:
    report.update(passed=False,error=str(exc)[-1500:])
    raise
finally:
    if mode=='full':
        data=json.dumps(report,indent=2)
        for val,key in [(str(work),'$WORK'),(str(target),'$CARGO_TARGET_DIR'),(laser,'$LASER'),(str(root),'$CRATE')]:
            data=data.replace(val,key)
        (src/'evidence.json').write_text(data+'\n')
