"""Compare CLI feedback transformations against the original Rust functions."""
from pathlib import Path
import json,os,re,shutil,sys
sys.path[:0]=['feedback/oracle','oracle','fix/oracle']
import submit,collector,transport,sent,incoming,settings,results,inputs,run,batch,surface,identity,ledger,audit,actions,notes,policy,config,changed,lifecycle,wire,store,staging,local
from replay import lit

group=Path('feedback').resolve()
oracle=group/'oracle'
w=run.work
report=run.report
mode=run.mode

def source():
    header=''
    for mod,*names in (r.split() for r in (group/'imports').read_text().splitlines()):
        header+='from "'+mod+'" import '+', '.join(names)+'\n'
    for file in Path('vendor/base').glob('*.lsrk'):shutil.copy(file,w)
    shutil.copy('catalog/vendor/base/digest.lsrk',w)
    folder=Path(os.environ.get('KMUTATE_ROOT','.'))/'feedback'
    return header+'\n'.join((folder/name).read_text() for name in (group/'join.list').read_text().splitlines())

def replay():
    tests="""
fn xf_check(s,a,u: Slice[u8],matches,hits: u32) -> bool:
    var tmp: FixedArray[u8,512]=fixed_new()
    var d: FixedArray[u8,512]=fixed_new()
    var stats: FixedArray[u32,2]=fixed_new()
    let n=xcli_redact(s:,edit tmp: tmp.as_mut_slice(),edit d: d.as_mut_slice(),edit stats: stats.as_mut_slice())
    if n!=as_i64(a.len) or stats[0]!=matches or stats[1]!=hits or not d.as_slice().eq_at(0,a): return false
    let b=xcli_repro_url(s:,edit d: d.as_mut_slice())
    return b==as_i64(u.len) and d.as_slice().eq_at(0,u)
""".replace('    ','\t')
    for i,(s,a,u,m,h) in enumerate(inputs.rows((oracle/'answers.bin').read_bytes())):
        tests+=f'pub fn test_xcli_redact_{i}() -> bool:\n\treturn xf_check(s: {lit(s)},a: {lit(a)},u: {lit(u)},matches: {m},hits: {h})\n'
    return tests

def compare():
    report['rustc']=run.run('rustc','--version').strip()
    shutil.copy(oracle/'cases.rs',w)
    shutil.copytree(oracle/'adapter',w/'adapter')
    shutil.copy(run.tree/'cli/src/ops/feedback/redact.rs',w)
    run.run('rustc','--edition','2024','-O','--cfg','adapted','cases.rs','-L','.','-lstatic=manual','-o','cases')
    for extra in (True,False):
        (w/'words.bin').write_bytes(inputs.inputs(run.tree,extra))
        run.run(w/'cases')
        if not extra:assert (w/'answers.bin').read_bytes()==(oracle/'answers.bin').read_bytes()
    report['comparisons']=20000+sum(1 for _ in inputs.rows((oracle/'answers.bin').read_bytes()))

def mutations(body,tests):
    cases=list(inputs.rows((oracle/'answers.bin').read_bytes()))
    def number(text):
        return 'redact_'+str(next(i for i,r in enumerate(cases) if r[0]==text.encode()))
    seeds=[
        ('pem','b"private key"','b"public key"',number('-----BEGIN PRIVATE KEY-----x')),
        ('header','b"basic "','b"xasic "',number('authorization = Basic one')),
        ('userinfo','if c==64: at=j','if c==65: at=j',number('ftp://u:p@h/?x')),
        ('flag','if mode==3:', 'if mode==33:',number('--TOKEN dummy;')),
        ('value','if s.len<4: return true','if s.len<=4: return true',number('password: abcd')),
        ('known','s.len==20 and (','s.len==19 and (',number('ASIA'+'0'*16)),
        ('entropy','s.len<32 or','s.len<=32 or',number('aB1cD2eF3gH4iJ5kL6mN7oP8qR9sT0uV')),
        ('host','if not dot: return 0','if dot: return 0',number('https://a.b/')),
        ('fragment','s[j]==63 or s[j]==35','s[j]==63 or s[j]==36',number('https://a.b#x')),
    ]
    return batch.refuse(run,body,tests,['redact'],seeds,4,'feedback')

def main():
    assert mode in ('all','sample','k','bench')
    body=source()
    redaction=replay()
    summary=surface.replay(oracle)
    identifiers=identity.replay(oracle)
    log=ledger.replay(oracle)
    receipts=audit.replay(oracle)
    dispatch=actions.replay(oracle)
    author=notes.replay(oracle)
    decisions=policy.replay(oracle)
    preferences=config.replay(oracle)
    paths=changed.replay(oracle)
    sessions=lifecycle.replay(oracle)
    codecs=wire.replay(oracle)
    writes=store.replay()
    envelopes=staging.replay(oracle)
    tests=redaction+summary+identifiers+log+receipts+dispatch+author+decisions+preferences+paths+sessions+codecs+writes+envelopes+local.replay(oracle)
    tests+=collector.replay(oracle)
    tests+=submit.replay(oracle)
    tests+=transport.replay(oracle)
    tests+=sent.replay(oracle)
    tests+=incoming.replay(oracle)
    tests+=settings.replay(oracle)
    tests+=results.replay(oracle)
    print(w,flush=True)
    if mode!='sample':
        run.build(body)
        report['tests']=run.replay(body,tests)
        print(report['lean'],report['tests']['passed'],flush=True)
    names=re.findall(r'^pub fn (test_xcli_\w+)\(\)',tests,re.M)
    wasm=tests.replace('pub fn test_xcli_', '@export_abi\npub fn test_xcli_')
    (w/'manual.lsrk').write_text(body+'\n'+wasm+'\n')
    args=[a for name in re.findall(r'@export_abi\npub fn (\w+)',body+wasm) for a in ('--wasm-export','laser_'+name)]
    build=json.loads(run.run(run.laser,'build','manual.lsrk','--target=wasm32','--lean','--release',*args,'--json'))
    assert build['ok'] and build['verification_mode']=='lean4'
    calls=int(run.run('node',oracle/'wasm.mjs',len(names)))
    report['wasm32']=dict(calls=calls,approved=build['lean_approved'],residual=build['lean_total']-build['lean_approved'])
    print(report['wasm32'],flush=True)
    if mode in ('all','bench'):
        compare()
        report['identities']=identity.compare(run,w,oracle)
        report['ledger']=ledger.compare(run,w,oracle)
        report['timestamps']=100000
        report['audits']=audit.compare(run,w,oracle)
        report['dispatch']=actions.compare(run,w,oracle)
        report['author']=notes.compare(run,w,oracle)
        report['policy']=policy.compare(run,w,oracle)
        report['config']=config.compare(run,w,oracle)
        report['changed']=changed.compare(run,w,oracle)
        report['lifecycle']=lifecycle.compare(run,w,oracle)
        report['wire']=wire.compare(run,w,oracle)
        report['collector']=collector.compare(run,w,oracle)
        report['submit']=submit.compare(run,w,oracle)
        report['transport']=transport.compare(run,w,oracle)
        report['sent']=sent.compare(run,w,oracle)
        report['incoming']=incoming.compare(run,w,oracle)
        report['settings']=settings.compare(run,w,oracle)
        report['local']=local.compare(run,w,oracle)
        report['staging']=staging.compare(run,w,oracle)
        report['summaries']=surface.compare(run,w,oracle)
        print(report['comparisons'],report['summaries'],flush=True)
    if mode=='bench':
        import cost
        cost.measure(w,oracle,report)
        cost.measure(w,oracle,report,"surface_cases")
        cost.measure(w,oracle,report,"identity_cases")
        cost.measure(w,oracle,report,"ledger_cases")
        cost.measure(w,oracle,report,"append_cases")
        cost.measure(w,oracle,report,"audit_cases")
        cost.measure(w,oracle,report,"action_cases")
        cost.measure(w,oracle,report,"note_cases")
        cost.measure(w,oracle,report,"policy_cases")
        cost.measure(w,oracle,report,"config_cases")
        cost.measure(w,oracle,report,"changed_cases")
        cost.measure(w,oracle,report,"lifecycle_cases")
        cost.measure(w,oracle,report,"wire_cases")
        cost.measure(w,oracle,report,"collector_cases")
        cost.measure(w,oracle,report,"submit_cases")
        cost.measure(w,oracle,report,"transport_cases")
        cost.measure(w,oracle,report,"sent_cases")
        cost.measure(w,oracle,report,"incoming_cases")
        cost.measure(w,oracle,report,"settings_cases")
        cost.measure(w,oracle,report,"local_cases")
        cost.measure(w,oracle,report,"staging_cases")
    if mode=='all':
        report['mutations']=(mutations(body,redaction)
            +surface.mutations(run,batch,body,summary)
            +identity.mutations(run,batch,body,identifiers)
            +ledger.mutations(run,batch,body,log)
            +audit.mutations(run,batch,body,receipts)
            +actions.mutations(run,batch,body,dispatch)
            +notes.mutations(run,batch,body,author)
            +policy.mutations(run,batch,body,decisions)
            +config.mutations(run,batch,body,preferences)
            +changed.mutations(run,batch,body,paths)
            +lifecycle.mutations(run,batch,body,sessions)
            +wire.mutations(run,batch,body,codecs)
            +store.mutations(run,batch,body,writes)
            +staging.mutations(run,batch,body,envelopes)
            +collector.mutations(run,batch,body,collector.replay(oracle))
            +submit.mutations(run,batch,body,submit.replay(oracle))
            +transport.mutations(run,batch,body,transport.replay(oracle))
            +sent.mutations(run,batch,body,sent.replay(oracle))
            +incoming.mutations(run,batch,body,incoming.replay(oracle))
            +settings.mutations(run,batch,body,settings.replay(oracle))
            +results.mutations(run,batch,body,results.replay(oracle))
            +local.mutations(run,batch,body,local.replay(oracle)))
        (group/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    shutil.rmtree(w)

if __name__=='__main__': main()
