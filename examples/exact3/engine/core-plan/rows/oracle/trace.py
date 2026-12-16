from pathlib import Path
import json,re,shutil,subprocess,witness

def original(text,name):
    return re.search(r'^( *)(?:pub(?:\([^)]*\))? )?fn '+name+r'(?:<[^>]*>)?\(.*?\n\1}',text,re.M|re.S)[0]

def prepare(src,work):
    src=src/'state'
    base=(src/'rows.rs').read_text()
    remade=(src/'rows/remade.rs').read_text()
    stage=(src/'rows/install.rs').read_text()
    app=(src/'append.rs').read_text()
    for name in ['index','runs']:shutil.copy(src/'rows'/(name+'.rs'),work)
    feed=(src/'list/work_tests/page_tests.rs').read_text()
    const=re.search('const FEED:.*?"#;',feed,re.S)[0]
    subjects=re.search('for subject in (\\[.*?\\]) \\{',feed,re.S)[1]
    (work/'feed.rs').write_text('{'+const+subjects+'''.iter().map(|subject|{
       let source=FEED.replace("in rows key=",&format!("in {subject} key="));
       Plan::decode(&contract::compile(&source).unwrap().encode()).unwrap()
    }).collect()}''')
    private='\n'.join(original(base,n) for n in ('prefix','owner','increasing','identical'))
    private+='\n'+base[base.index('pub(crate) enum Failure'):base.index('impl From<CoreFault>')]
    private+='\nimpl Rows{'+original(remade,'recharge')+'}\n'
    private+='\n'.join(original(app,n) for n in ('alias','lengths'))
    private+='impl Rows{'+original(remade,'identities')+original(remade,'address')
    private+='fn original_groups(&self,patch:&Patch,sites:&[String],expected:Vec<String>,nested:Vec<(String,usize,Vec<String>)>)->Result<bool,Failure>{'
    private+=remade[remade.index('        let under = |address:'):remade.index('        if !own.is_empty()')]
    private+='for (_,_,sub) in &mut inner {sub.dedup();} Ok(own==expected && inner==nested)}}'
    private+=Path('oracle/groups.rs').read_text()+Path('oracle/adapter/project.rs').read_text()
    private+=Path('oracle/adapter/key.rs').read_text()+Path('oracle/patch.rs').read_text()
    (work/'private.rs').write_text(private.replace('pub(super) fn','fn'))
    (work/'stage.rs').write_text(stage[stage.index('struct Order'):stage.index('impl Patch {')]+
        'impl Rows{'+original(stage,'stage_order')+'}\n'+'''pub(super) fn strategy(r:&Rows,p:&Patch)->(usize,usize){
        match r.stage_order(p).unwrap().moves{
            Moves::Appended(_)=>(1,p.runs.as_ref().unwrap().len),
            Moves::Truncated(n)=>(2,n),
            Moves::Moved{after,..}=>(3,after.capacity()),
        }
    }'''+Path('oracle/transfers.rs').read_text())
    adapter,access=Path('oracle/adapter/cohort.rs').read_text().split('impl Kept{')
    (work/'batch_kept.rs').write_text('impl Kept{'+access)
    adapter=adapter.replace('struct Batch {','pub(super) struct Batch {')
    adapter=re.sub(r'    fn (new|publish|row|value)\(',r'    pub(super) fn \1(',adapter)
    adapter+=Path('oracle/adapter/enclosing.rs').read_text()
    (work/'batch_adapter.rs').write_text(adapter.replace('concat!(env!("OUT_DIR"),"/cohort.rs")','"abi/cohort.rs"'))
    shutil.copy('oracle/cohort_trace.rs',work)
    wrappers(work)
    for file,native in [('rows',True),('patch',False)]:
        methods=[v for v in witness.runs.values() if v.startswith('cp_rows_')==native]
        (work/f'observed_{file}.rs').write_text(witness.binding((work/f'abi/{file}.rs').read_text(),methods))
    src=Path('oracle/trace.rs').read_text().replace('include!("abi/rows.rs")','include!("observed_rows.rs")')
    (work/'trace.rs').write_text(src+'\n'+witness.module())

def harvest(src,work,run,mode,existing=None):
    prepare(src,work)
    cmd='cargo test --locked --offline --no-run --lib --message-format=json -p exact-core-plan'.split()
    output=existing or subprocess.check_output(cmd,cwd=src,text=True)
    deps=set()
    extern={}
    needed='exact_core exact_core_plan exact_plan exact_core_regions exact_core_data exact_core_eval serde_json contract'.split()
    for line in output.splitlines():
        obj=json.loads(line)
        if obj['reason']=='compiler-artifact':
            for file in obj['filenames']:
                if file.endswith(('.rlib','.so','.dylib')):
                    deps.add(str(Path(file).parent))
                    name=obj['target']['name']
                    if name in needed:extern[name]=file
    assert len(extern)==len(needed)
    run(2,'rustc','--edition=2021','-O','-Cdebug-assertions=yes','trace.rs','-L','abi','-lstatic=cprows','-lstatic=patch','-lstatic=rowstore','-lstatic=cohort',*['-Ldependency='+p for p in sorted(deps)],*[f'--extern={k}={v}' for k,v in extern.items()])
    output=run(2,'./trace')
    path=Path('oracle/trace.jsonl')
    if mode=='harvest':path.write_text(output)
    assert output==path.read_text()
    return len(output.splitlines())

def suite(literal,group=None):
    sections=[]
    if group in [None,'runs','install','turn']:sections.append('structure')
    if group in [None,'append']:sections.append('code')
    if group in [None,'remade']:sections.append('charges')
    s='\n'
    if sections==['code']:s+='fn cp_rows_fill('+Path('oracle/structure.lsrk').read_text().split('fn cp_rows_fill(')[1].split('fn cp_rows_fill64')[0]
    for section in sections:s+=Path('oracle/'+section+'.lsrk').read_text()+'\n'
    tests=[]
    def call(fn,labels,args):
        items=[]
        assert len(args)==len(labels.split())
        for label,v in zip(labels.split(),args):
            if isinstance(v,list):v=literal(v,1 if label in ['code','lis','mask','key','want','address'] else 4)
            items.append(label+': '+str(v).lower())
        return 'cp_rows_'+fn+'('+', '.join(items)+')'
    for i,line in enumerate(dict.fromkeys(Path('oracle/trace.jsonl').read_text().splitlines())):
        name,*args=json.loads(line)
        if name=='runs' and 'structure' in sections:
            args[13:14]=args[13]
            f=call('order_trial','old length capacity a b runs added dropped mask visits ids mapped indices kind room values lis edits',args)
            tests.append(f'\tlet check{i}={f}\n\tif check{i}!=0: return {i+1}')
            continue
        if name=='code' and 'code' in sections:f=call('code_trial','code slots deriving steps pages flats changes index own',args)
        elif name=='alias' and 'code' in sections:f=call('alias','slots resource projected',args[:-1])+'=='+str(args[-1])
        elif name=='owner' and 'charges' in sections:f=call('owner','path address',['b"/0"',args[0]])+'=='+str(args[1])
        elif name=='address' and 'charges' in sections:f=call('address_trial','key want',args)
        elif name=='charge' and 'charges' in sections:f=call('charge_trial','before after limit status bytes',args)
        else:continue
        tests.append(f'\tif not ({f}): return {i+1}')
    for i in range(0,len(tests),4):
        s+=f'\npub fn test_cp_rows_trace_{i}() -> u32:\n\tfacets fuel\n'+'\n'.join(tests[i:i+4])+'\n\treturn 0\n'
    return s

# Disable a single direct method in the disposable run adapter. Every
# fault must compile and fail the comparison to the real Rust module.
skips={
    'new':'Self(core::cell::RefCell::new(patch_api::host::Session::new(1).unwrap()))',
    'view':'View{len:0,triples:vec![],ends:vec![],text:vec![]}',
    'map_old':'None','index_of':'None','identities':'vec![]',
    'structure_runs':'(vec![],vec![])','identity':'None','stands':'None',
    'same_item':'false','at':'""','unique_len':'None','identity_index':'None'
}

def wrappers(work):
    shutil.copy('oracle/adapter/index.rs',work/'adapted_index.rs')
    s=Path('oracle/adapter/runs.rs').read_text()+Path('oracle/adapter/key.rs').read_text()
    s=s.replace('concat!(env!("OUT_DIR"),"/patch.rs")','"observed_patch.rs"')
    for name,value in skips.items():
        m,=re.finditer(r'fn '+name+r"(?:<'a>)?\([^\n]*?\{",s)
        s=s[:m.end()]+'if std::env::var("CP_ROWS_METHOD").as_deref()==Ok("'+name+'"){return '+value+';}'+s[m.end():]
    # Use the real Rust lookup on a loan of the K spans. Even when the
    # value agrees, the view call must not count as a position call.
    lookup='self.0.borrow_mut().position(0,old_idx as u64)'
    assert s.count(lookup)==1
    s=s.replace(lookup,'''if std::env::var_os("CP_ROWS_RUST_LOOKUP").is_some(){
        let view=self.view();
        let runs=view.triples.chunks_exact(3).map(|a|
            (a[0] as usize,a[1] as usize,a[2] as usize)).collect();
        return crate::runs::RunPatch{runs,len:view.len,inserted:vec![]}.map_old(old_idx)
    }
    '''+lookup)
    (work/'adapted_runs.rs').write_text(witness.watch(s,witness.runs))
    shutil.copy('oracle/wrappers.rs',work)

def refuse_skips(work):
    import os
    refused=[]
    for name in skips:
        r=subprocess.run(['./trace','transfers'],cwd=work,env=dict(os.environ,CP_ROWS_METHOD=name),stderr=subprocess.PIPE,timeout=25)
        assert r.returncode==101 and b'panicked' in r.stderr,name
        refused.append(name)
    observed=witness.controls(work,['./trace','transfers'],witness.runs)
    result=subprocess.run(['./trace','transfers'],cwd=work,env=dict(os.environ,CP_ROWS_RUST_LOOKUP='1'),
                          capture_output=True,timeout=25)
    assert result.returncode==101 and b'missing K call in map_old' in result.stderr,result.stderr[:300]
    return dict(call_checks=observed,rust_lookup_refused=True,command='CP_ROWS_METHOD=$method ./trace transfers',exit=0,bypasses_refused=len(refused),methods=refused)
