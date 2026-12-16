"""Fresh Rust captures, differential checks and mutation audit for Forma."""
from pathlib import Path
import hashlib,shutil,sys
sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'oracle'))
import group_runner as g
import collect,traces,wire,protocol,journal,recovery,options,design,commit,startup,history,snapshot_vectors,retention,transaction,reply,read,admission,frontend,messages,publication,channel,packets,presentation

modules=('wire','protocol','journal','recovery','options','design','commit','startup','history','snapshot','retention','transaction','reply','read','admission','frontend','messages','publication','channel','presentation')
w=g.work

def stage():
    for m in modules:
        shutil.copyfile(g.repo/(m+'.lsrk'),w/(m+'.lsrk'))
    for m in ['text','radix','digest','number','fields','pull','json','cursor']:
        shutil.copyfile(g.repo.parent/'vendor/base'/(m+'.lsrk'),w/(m+'.lsrk'))

    cli=g.repo.parent
    for p in (cli/'paths/root.lsrk',cli/'paths/exports.lsrk',cli/'paths/workspace_policy.lsrk',cli/'shared.lsrk',cli/'forma_view/temporary.lsrk'):
        shutil.copyfile(p,w/p.name)

def compare(name):
    if (w/name).read_bytes()!=(g.oracle/name).read_bytes():
        raise RuntimeError(f'{name} differs from committed oracle')

def check():
    stage()
    rows=collect.collect()
    seen=traces.manifest(w,rows)
    compare('observed.tsv')
    g.evidence['cases']=dict(original=len(rows),observations=len(seen),requests=sum('request' in r for r in seen))
    wire.generate()
    protocol.generate(seen)
    journal.generate(seen)
    recovery.generate(seen)
    options.generate(seen)
    design.generate(seen)
    commit.generate(seen)
    startup.generate(seen)
    history.generate(seen)
    snapshot_vectors.generate(seen)
    retention.generate(seen)
    transaction.generate(seen)
    reply.generate(seen)
    read.generate(seen)
    admission.generate(seen)
    frontend.generate(seen)
    messages.generate(seen)
    publication.generate(seen)
    channel.generate(seen)
    presentation.generate(seen)
    raw=packets.generate(seen)
    if raw!=(g.oracle/"packets.sha256").read_text().strip():
        raise RuntimeError("standalone plan or malformed input changed")
    packets.check()
    digest=hashlib.sha256((w/'stream_test.lsrk').read_bytes()).hexdigest()
    if digest!=(g.oracle/'stream.sha256').read_text().strip():
        raise RuntimeError("joined server comparison changed")
    g.run(2,'stream',[g.laser,'test','stream_test.lsrk'])
    assert g.evidence['rungs']['2'][-1]['passed']==sum('request' in r and r['reply']!=None for r in seen)
    reply.wasm('stream')
    out=[]
    for m in modules:
        h=hashlib.sha256((w/(m+'_test.lsrk')).read_bytes()).hexdigest()
        out.append(f'{m}\t{h}\n')
    (w/'vectors.sha256').write_text(''.join(out))
    compare('vectors.sha256')
    for m in modules:
        g.run(1,'lean_'+m,[g.laser,'build',m+'.lsrk','--release','--lean'])
        g.run(2,m,[g.laser,'test',m+'_test.lsrk'])
        count=(w/(m+'_test.lsrk')).read_text().count('pub fn test_cli_')
        assert count==g.evidence['rungs']['2'][-1]['passed']>0
        if m=='reply':reply.wasm()
        else:g.wasm_replay(m+'_wasm',(m,))
        g.audit(m)

if __name__=='__main__':g.finish(check)
