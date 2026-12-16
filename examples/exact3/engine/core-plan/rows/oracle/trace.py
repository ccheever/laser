from pathlib import Path
import json,re,shutil,subprocess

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
    shutil.copy('oracle/trace.rs',work)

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
    run(2,'rustc','--edition=2021','-O','trace.rs','-L','abi','-lstatic=cprows','-lstatic=patch',*['-Ldependency='+p for p in sorted(deps)],*[f'--extern={k}={v}' for k,v in extern.items()])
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
    if sections==['code']:s+='fn cp_rows_fill'+Path('oracle/structure.lsrk').read_text().split('fn cp_rows_fill')[1].split('fn cp_rows_gaps')[0]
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
