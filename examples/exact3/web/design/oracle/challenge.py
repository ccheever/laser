"""Run the real Cargo adapters with a changed successful native return."""
from stage import root,work
from integrate import execute,dest,tree
import json, os, re, sys, subprocess, platform
from pathlib import Path

def executable(label,target):
    log=(work/(label+'.log')).read_text()
    found=re.findall(r'^ +Running (?:unittests |tests/)'+re.escape(target)+r' \((.+)\)$',log,re.M)
    assert len(found)==1 and Path(found[0]).is_file(),(label,target,found)
    return found[0]

def invoke(binary,args,op=''):
    path=work/'challenge.trace'
    path.unlink(missing_ok=True)
    env=dict(os.environ,DESIGN_CORRUPT=op,DESIGN_WITNESS=str(path),RUST_TEST_THREADS='1',
             NODE_OPTIONS='--require="'+str(root.parent/'oracle/tempdir.cjs')+'"')
    if not op: env.pop('DESIGN_CORRUPT')
    block=['sandbox-exec','-p','(version 1)(allow default)(deny network*)'] if platform.system()=='Darwin' else [sys.executable,'-B',root.parent/'oracle/offline.py']
    p=subprocess.run([*block,binary,*args],cwd=dest/'web',env=env,capture_output=True,text=True,timeout=180)
    hits={line.split(':')[-1] for line in path.read_text().splitlines()} if path.exists() else set()
    return p,hits

def test_returns(variant):
    label={'broad':'linked','scoped':'linked-forma','owners':'linked-owner'}[variant]
    inventory=json.loads((root/'oracle/entries.json').read_text())[variant]
    need={site.split(':')[-1] for f in inventory.values() for site in f['sites']}
    results={}
    for source,target in [('probe-'+variant,'src/lib.rs'),(label,'token_shape.rs'),(label,'token_edits.rs')]:
        binary=executable(source,target)
        args=['tokens::audit_'] if target=='src/lib.rs' else []
        listing,_=invoke(binary,['--list',*args])
        assert not listing.returncode,listing.stderr
        names=re.findall(r'^(\S+): test$',listing.stdout,re.M)
        # These extra invocations require a green baseline. The unmodified
        # primary Cargo run keeps the red resident publication case.
        for case in names:
            if case in ('tokens::audit_pair_wire','resident_publications_select_optional_paint_helpers'):continue
            args=['--exact',case]
            base,hits=invoke(binary,args)
            assert base.returncode==0 and '1 passed' in base.stdout,(case,base.stdout[-600:],base.stderr[-400:])
            for op in sorted((hits & need)-results.keys()):
                trial,seen=invoke(binary,args,op)
                assert op in seen,(case,op)
                if trial.returncode==101 and '1 failed' in trial.stdout:
                    results[op]=dict(binary=target,case=case)
                else:
                    assert trial.returncode==0,(case,op,trial.returncode,trial.stderr[-300:])
    print('Cargo challenges',variant,len(results),'unresolved',sorted(need-results.keys()),flush=True)
    (work/(variant+'.challenges')).write_text(json.dumps(results,sort_keys=True,indent=2))

def discard(path):
    name='tokens::audit_pair_wire'
    params=['--lib','--','--exact',name]
    op='web_design_prepare_token_edit'
    good=executable('probe-broad','src/lib.rs')
    ok,sites=invoke(good,params[2:],op)
    assert not ok.returncode and op in sites and '1 passed' in ok.stdout,ok.stdout[-600:]
    normal=path.read_text()
    wire='let action=k::web_design_prepare_token_edit(0,paired,false,true,true).unwrap();'
    assert normal.count(wire)==1
    # Take the Rust answer from the pinned function itself. Both K calls
    # still execute. Only the rest of pair_color ignores the action.
    tokens=(tree/'web/src/tokens.rs').read_text()
    a=tokens.index('        if !self.sheets.is_empty()',tokens.index('    fn pair_color('))
    b=tokens.index('        let mut next = self.clone();',a)
    changed=normal.replace(wire,'let _='+wire.split('=',1)[1]+'\n'+tokens[a:b]+'        let action=1;')
    try:
        path.write_text(changed)
        baseline=execute('probe-rust-answer',True,extra=['--lib','tokens::audit_shape_pair_and_refusal'])
        assert baseline['passed']==1 and baseline['exit']==0
        os.environ['DESIGN_CORRUPT']=op
        bad=execute('probe-discarded',True,extra=params)
        assert bad['failures']==[name] and bad['exit']==101,bad
        assert 'pair_color discarded the challenged token decision' in (work/'probe-discarded.log').read_text()
        assert any(s.endswith(':'+op) for s in (work/'probe-discarded.trace').read_text().splitlines())
    finally:
        os.environ.pop('DESIGN_CORRUPT',None)
        path.write_text(normal)
