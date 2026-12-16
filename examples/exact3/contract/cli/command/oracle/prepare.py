"""Generate executable comparisons and committed digests for the command group."""
import hashlib
from pathlib import Path
import shutil
import sys
import group_runner as g
import verify_vectors,options_vectors,dispatch_vectors,ts_vectors,flow_vectors

modules=('verify','options','dispatch','ts','ts_reply','ts_request','ts_io','build','advice','main','messages','output','report','summary','publication','preview')
w=g.work

def copy_sources():
    cli=g.repo.parent
    for name in modules:shutil.copyfile(g.repo/(name+'.lsrk'),w/(name+'.lsrk'))
    for name in ['fields','number','text','cursor','pull','radix','json']:
        shutil.copyfile(cli/'vendor/base'/(name+'.lsrk'),w/(name+'.lsrk'))
    for src in [cli/'shared.lsrk',*(cli/'paths'/(name+'.lsrk') for name in ['root','exports','workspace_policy'])]:
        shutil.copyfile(src,w/src.name)
    ts_vectors.provider(cli,w)
    ts_vectors.debug_provider(cli,w)
    import advice_vectors
    advice_vectors.provider(cli,w)

def unit(src,name):
    g.run(2,'compile_'+name,['rustc','--edition=2024',src,'-o',name])
    g.run(2,'compile_'+name+'_unit',['rustc','--edition=2024','--test',src,'-o',name+'-test'])
    output=g.run(2,'original_'+name,['./'+name+'-test'])
    assert '1 passed; 0 failed' in output

def observe(name,data):
    # The arguments are bytes and contain embedded NUL terminators.
    return g.run(2,name+'_vectors',[sys.executable,'-c',
        'import subprocess,sys;subprocess.run([sys.argv[1]],stdin=open(sys.argv[2],"rb"),check=True)',
        './'+name+'-ref',data])

def generate():
    copy_sources()
    shutil.copyfile(g.rust/'contract/cli/src/verify.rs',w/'upstream.rs')
    shutil.copyfile(g.oracle/'verify.rs',w/'harness.rs')
    unit('harness.rs','wrapped')
    verify_vectors.generate(w)
    data=options_vectors.prepare(g.rust,w)
    unit('options.rs','options-ref')
    options_vectors.generate(w,data,observe('options','args.bin'))
    import preflight_vectors
    records=preflight_vectors.prepare(g.rust,w)
    g.run(2,"compile_preflight",["rustc","--edition=2024","preflight.rs","-o","preflight-ref"])
    preflight_vectors.generate(w,records,observe("preflight","preflight.bin"))
    dispatch_vectors.prepare(g.rust,w)
    g.run(2,'compile_dispatch',['rustc','--edition=2024','dispatch.rs','-o','dispatch-ref'])
    (w/'dispatch.expected').write_text(observe('dispatch','dispatch.bin'))
    dispatch_vectors.generate(w)
    ts_vectors.prepare(g.rust,w)
    g.run(2,'compile_ts',['rustc','@ts.args'])
    ts_vectors.replies(w)
    ts_vectors.requests(g.rust,w)
    ts_vectors.io_cases(w)
    flow_vectors.generate(w)
    import advice_vectors
    fixtures=advice_vectors.prepare(g.rust,w)
    g.run(2,'compile_advice',['rustc','@advice.args'])
    advice_vectors.generate(w,fixtures,observe('advice','advice.bin'))
    import main_vectors
    main_vectors.prepare(g.rust,w)
    g.run(2,'compile_paired',['rustc','--edition=2024','paired.rs','-o','paired-ref'])
    main_vectors.generate(w,observe('paired','paired.bin'))
    import message_vectors
    message_vectors.generate(g)
    import output_vectors
    output_vectors.generate(g)
    import report_vectors
    report_vectors.generate(g)
    import summary_vectors
    summary_vectors.generate(g)
    import publication_vectors
    publication_vectors.generate(g)
    import preview_vectors
    preview_vectors.generate(g)
    for src,dest in [('requests','ts_request'),('io','ts_io'),('flow','build')]:
        shutil.copyfile(w/(src+'_test.lsrk'),w/(dest+'_test.lsrk'))
    shutil.copyfile(w/'ts_test.lsrk',w/'ts_reply_test.lsrk')
    ts_vectors.ibc(w)
    records=[]
    for name in modules:
        digest=hashlib.sha256((w/(name+'_test.lsrk')).read_bytes()).hexdigest()
        records.append(f'{name}\t{digest}\n')
    (w/'vectors.sha256').write_text(''.join(records))
