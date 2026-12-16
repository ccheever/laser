from harvest import cargo,prepare,src,tree,work,env,flags,package
from adapter.install import install,link
from pathlib import Path as P

def bridge():
    prepare()
    link(tree,work/'abi')
    install(src)
    # Inject bypasses into this test-only copy. No switch enters the K sources.
    for name,marker,early in [
        ('publication','let code=self.0.borrow_mut().finish','return Err("no accepted projection".into());'),
        ('routing','let mut work=vec![0;3*self.rows.visits.len()]', 'return Rows::default();'),
        ('image_sizes','let (loan,bytes,slots)', 'return Verdict::Idle;'),
        ('publication','let (nodes,edges,roots,mut rows)', 'return Ok(Vec::new());'),
        ('publication/structure','let mut input=Vec::with_capacity(slots.len()*3);',
         'return Self{at,end,depth,parts:Vec::new(),held:Vec::new()};')]:
        path=src/(name+'.rs')
        text=path.read_text()
        assert text.count(marker)==1
        test_key='epoch' if 'borrow_mut().finish' in marker else name
        path.write_text(text.replace(marker,
            'if std::env::var("CE_PROJECTION_SKIP").as_deref()==Ok("'+test_key+'"){'+early+'}\n        '+marker))
    path=src/'publication.rs'
    text=path.read_text()
    needle='let count=ce_bindings::ce_projection_stage_edits'
    assert text.count(needle)==1
    path.write_text(text.replace(needle,'let count=if std::env::var("CE_PROJECTION_SKIP").as_deref()==Ok("stage"){0}else{ce_bindings::ce_projection_stage_edits')
        .replace('(&pending,&mut output).unwrap();','(&pending,&mut output).unwrap()};'))
    path=src/'image_sizes.rs'
    text=path.read_text()
    marker='let before=self.view.epoch.active(self.view.generation);'
    assert text.count(marker)==1
    text=text.replace(marker,'let before=if std::env::var("CE_PROJECTION_SKIP").as_deref()==Ok("reader"){0}else{self.view.epoch.active(self.view.generation)};')
    call='assert!(self.host.image_intrinsics.0.get_mut().commit(0,&loan,&update).unwrap());'
    assert text.count(call)==1
    path.write_text(text.replace(call,'if std::env::var("CE_PROJECTION_SKIP").as_deref()!=Ok("commit"){'+call+'}'))
    path=src/'publication/structure.rs'
    text=path.read_text()
    call='let size=ce_bindings::ce_projection_schedule'
    assert text.count(call)==1
    path.write_text(text.replace(call,'let size=if std::env::var("CE_PROJECTION_SKIP").as_deref()==Ok("schedule"){0}else{ce_bindings::ce_projection_schedule')
        .replace('&mut spans,&mut permutation,&mut visits).unwrap();','&mut spans,&mut permutation,&mut visits).unwrap()};'))
    for name in ('native_views','wave2_image_sizes'):
        rel='engine/core-engine/tests/'+name+'.rs'
        assert (tree/rel).read_bytes()==(P(env['RUST_TREE'])/rel).read_bytes()

def run(short=False):
    bridge()
    results={}
    for key,opts in [('assigned',['exact-core-engine','--test','wave2_image_sizes','--test','native_views']),
                     ('library',['exact-core-engine','--lib']),('dependent',['exact-engine-worker']),
                     ('engine',['exact-core-engine'])]:
        results[key]=cargo('adapter_'+key,*opts)
        if short and results[key]['exit']: break
    if not short:
        if results['engine']['exit']: fixture(results['engine'],'adapter_engine')
        assert all(results[k]['passed'] and not results[k]['exit'] for k in ['assigned','library','dependent'])
        negative=[]
        for name,opts in [('image_sizes',['--test','wave2_image_sizes']),
                          ('publication',['--test','native_views']),
                          ('epoch',['--test','native_views']),
                          ('routing',['--lib','routing_tests::']),
                          ('reader',['--test','wave2_image_sizes']),
                          ('commit',['--test','wave2_image_sizes']),
                          ('schedule',['--lib','kept_tests::generated::']),
                          ('stage',['--lib','a_moved_row_republishes_only']),
                          ('publication/structure',['--lib','splice_keeps_adjacent'])]:
            env['CE_PROJECTION_SKIP']=name
            key='skip_'+name.split('/')[-1]
            r=cargo(key,'exact-core-engine',*opts)
            del env['CE_PROJECTION_SKIP']
            log=(work/(key+'.log')).read_text()
            assert r['exit']==101 and 'test result: FAILED.' in log
            r['bypassed']=name
            negative.append(r)
        return dict(flags=flags,results=results,negative=negative)
    return dict(flags=flags,results=results)

if __name__=='__main__':
    print(run(True))

def fixture(result,key):
    text=(work/(key+'.log')).read_text()
    errors=[line for line in text.splitlines() if line.startswith('error[')]
    assert result['exit']==101 and errors==['error[E0063]: missing field `clipboard` in initializer of `Links`'],text[-900:]
    site=next(x.strip() for x in text.splitlines() if 'core-link/tests/fixtures/body.expr:1:1' in x)
    causes=[line for line in text.splitlines() if line.startswith('error:')]
    assert len(causes)==1 and '(test "contract")' in causes[0] and '1 previous error' in causes[0],causes
    result['error']=errors[0]+' '+site
    result['failures']=[dict(test='contract',phase='compile',diagnostic=result['error'])]

def reference():
    prepare()
    result=cargo('stock_contract','exact-core-engine')
    if result['exit']: fixture(result,'stock_contract')
    return result
