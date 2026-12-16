"""Substitute successful ABI answers in the disposable projection bridge."""
import hashlib, json, os, subprocess
from pathlib import Path as P
from adapter.install import package
from run import work, abi, laser, run, source_code

def check():
    tree=work/'tree'
    path=tree/package/'publish-k/lib.rs'
    src=(work/'publish.lsrk').read_text()
    facts=json.loads((work/'projection.json').read_text())
    assert hashlib.sha256(src.encode()).hexdigest()==facts['sha256']
    assert src.startswith(source_code()+'\n')
    assert run(laser,'--version').strip()==facts['compiler']
    original=path.read_text()
    experiments=[
        ('queue_settle','publisher::tests::deltas_behind_fold_into_the_change_they_make',
         'matches!(pair as u32, 1 | 2)',3),
        ('view_finish','kept_tests::generated::a_move_with_an_insertion_and_reused_numbers_equal_the_comparison',
         'pair as u32 == 2',1),
        ('view_header_update','publication_guards::published_headers_survive_scroll_and_reset',
         'pair as u32 == 2',1)]
    altered=original
    for name,_,condition,result in experiments:
        at=f'crate::observe("{name}");\n        Ok(pair as u32)'
        assert altered.count(at)==1
        altered=altered.replace(at,f'''crate::observe("{name}");
        if {condition} && std::env::var("CE_WRONG_ANSWER").as_deref()==Ok("{name}") {{
            crate::observe("replaced_{name}");
            return Ok({result});
        }}
        Ok(pair as u32)''')
    info={}
    try:
        path.write_text(altered)
        for name,case,condition,result in experiments:
            for wrong in [False,True]:
                log=work/(name+str(int(wrong))+'.log')
                calls=log.with_suffix('.calls')
                calls.unlink(missing_ok=True)
                env=dict(os.environ,PUBLISH_ABI=str(abi),CE_CALLS=str(calls),CE_WRONG_ANSWER=name if wrong else '')
                cmd=['cargo','test','--offline','--locked','-p','exact-core-engine','--lib','--','--exact',case]
                with log.open('w') as stream:
                    r=subprocess.run(cmd,cwd=tree,env=env,stdout=stream,stderr=subprocess.STDOUT)
                text=log.read_text()
                ops=set(calls.read_text().splitlines())
                assert case+'\t'+name in ops
                assert (case+'\treplaced_'+name in ops)==wrong
                assert (f'test {case} ... '+('FAILED' if wrong else 'ok')) in text
                assert r.returncode==(101 if wrong else 0)
                print(name,'replacement rejected' if wrong else 'positive passed',flush=True)
            info[name]=dict(case=case,when=condition,substitute=result,control_exit=0,mutant_exit=101,
                            observed_replacement=True)
    finally:
        path.write_text(original)
    (work/'answers.json').write_text(json.dumps(dict(sha256=facts['sha256'],cases=info),indent=2)+'\n')

if __name__=='__main__': check()
