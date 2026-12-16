from pathlib import Path as P
import shutil,re,os,subprocess,json
from adapter.install import install,write,pkg,part

def restore(rust,tree):
    if not tree.is_dir():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target','.lake'))
    for path in [P('Cargo.lock'),pkg/'Cargo.toml',*(pkg/'src'/(name+'.rs') for name in
                'input input_scroll submit gesture_commit reorder host_commands state publish terminal_companion dialogs publisher covered journal clock_arm lib'.split())]:
        write(tree/path,(rust/path).read_text())

def capture(tree):
    src=tree/pkg/'src'
    # Keep both original bodies intact and add wrappers only at the two
    # private call sites. Project the same input loans as the adapter.
    height=part('gesture').split('pub(super) fn height_release_allowed')[1].split('input_k::')[0]
    path=src/'gesture_commit.rs'
    write(path,path.read_text().replace('fn height_release_allowed','fn stock_height')+
        '\npub(super) fn height_release_allowed'+height+'''
    let ok=stock_height(session,handle);
    crate::input::ce_trace(format!("height\\t{prop}\\t{rows:?}\\t{ok}"));
    ok
}
''')
    local=part('local').split('    let mut a=[0u64;11]')[0]
    path=src/'input.rs'
    data=path.read_text().replace('crate::native::local_drop(', 'ce_local_drop(')
    data=data.replace('                let delivery = |event| {','''                ce_trace(format!("drag\\t{}\\t{}\\t{}",*kind as u32,*request,event as u32));
                let delivery = |event| {''')
    data=data.replace('                        delivery(EventKind::Dragleave)','''                        ce_trace(format!("retry\\t{}\\t{}\\t{}",*kind as u32,*request,EventKind::Dragleave as u32));
                        delivery(EventKind::Dragleave)''')
    write(path,data+'\n'+local+'''
    let original=crate::native::local_drop(props,wire,event);
    let mut fields=Vec::<u64>::new();
    if let Some(Value::Record(row))=&original {
        for field in &row.as_slice()[..9] {
            fields.push(match field{
                Value::Number(x)=>x.to_bits(),Value::Bool(b)=>*b as u64,
                Value::List(items)=>items.as_slice().len() as u64,_=>unreachable!(),
            });
        }
        let Value::List(items)=&row.as_slice()[10] else {unreachable!()};
        fields.push(wire.split_once('\\n').unwrap().0.len() as u64);
        fields.push(((wire.match_indices('\\n').nth(4).unwrap().0 as u64+1)<<32)|items.as_slice().len() as u64);
    }
    ce_trace(format!("payload\\t{pool:?}\\t{accept}\\t{reject}\\t{:?}\\t{tag}\\t{fields:?}",wire.as_bytes()));
    original
}
pub(super) fn ce_trace(text:String){
    use std::io::Write;
    let mut f=std::fs::OpenOptions::new().create(true).append(true).open(std::env::var("CE_INPUT_TRACE").unwrap()).unwrap();
    writeln!(f,"{}\\t{}",std::thread::current().name().unwrap(),text).unwrap();
}
''')
    path=src/'submit.rs'
    text=path.read_text().replace('    pub(super) fn admit_shown_input(','''    pub(super) fn admit_shown_input(&mut self,event:Event,captured:bool)->Result<Event,Verdict>{
        let loan=match &event{
            Event::Shown{revision,generation,input} if captured=>match &**input {
                Event::Native{target,kind,..}=>Some((*revision,*generation,*target,*kind)),_=>None,
            },_=>None
        };
        let result=self.stock_admit(event,captured);
        if let Some((r,g,t,k))=loan{
            let answer=match &result{Ok(Event::Native{kind,..})=>32+*kind as u32,Err(v)=>*v as u32,_=>unreachable!()};
            crate::input::ce_trace(format!("admit\\t{}\\t{r}\\t{}\\t{g}\\t{}\\t{answer}",k as u32,t.revision,t.generation));
        }
        result
    }
    fn stock_admit(''')
    for name in ['kind','leave']:
        expr='self.navigable(target, '+name+').is_some()'
        text=text.replace(expr,'{let ok='+expr+'; crate::input::ce_trace(format!("nav\\t{}\\t{ok}",'+name+' as u32));ok}')
    write(path,text)
    path=src/'reorder.rs'
    text=path.read_text().replace('crate::publication::insert(', 'emit(')
    loan=P('oracle/stock_reorder.rs').read_text()
    a=text.index('    use exact_scene::Reorder;')
    b=text.index('    let mut lists_with_handles',a)
    end=text.index('\n}',b)
    text=text[:a]+loan+"""
    let mut records=Vec::<u32>::new();
    let mut emit=|sides:&mut exact_scene::Sides,r:Reorder,s:String|{
        let id=|s:&str|names.iter().position(|v|v==s).unwrap() as u32;
        let (a,b)=if r.role==0 {s.split_at(r.id_len as usize)}else{(s.as_str(),"")};
        let primary=if a.is_empty() && r.role==1 {names.iter().enumerate().skip(1).find(|(_,s)|s.is_empty()).unwrap().0 as u32}else{id(a)};
        records.extend([r.node,r.role,r.parent_list,r.row_node,r.flags,r.index,r.id_len,r.first_y.to_bits(),primary,id(b)]);
        crate::publication::insert(sides,r,s);
    };
"""+text[b:end]+"""
    if !records.is_empty(){crate::input::ce_trace(format!("reorder\\t{rows:?}\\t{records:?}"))}
"""+text[end:]
    write(path,text)

def run_tests(tree,work,flags,results,name,args):
    cmd=['cargo','test','--offline','--locked','--target-dir',work/('native' if flags else 'default'),
         '--no-fail-fast','-p',*args]
    print(name,*cmd,flush=True)
    env=dict(os.environ,RUSTFLAGS=flags)
    log=work/(name+'.log')
    with log.open('w') as stream:
        p=subprocess.run(cmd,cwd=tree,env=env,stdout=stream,stderr=subprocess.STDOUT)
    out=log.read_text()
    counts=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',out)
    result=results[name]=dict(command=' '.join(map(str,cmd)).replace(str(work)+'/',''),flags=flags,exit=p.returncode,
        **{label:sum(int(c[i]) for c in counts) for i,label in enumerate(['passed','failed','ignored'])})
    if p.returncode:
        result['diagnostics']='\n'.join(re.findall(r'(?m)^error\[.*(?:\n.*){0,5}|^---- .* stdout ----(?:\n.*){0,5}',out)) or out[-1400:]
        result['diagnostics']=re.sub(r'\(\d{4,}\) panicked','panicked',result['diagnostics']).replace(str(work),'$WORK')
        result['failures']=re.findall(r'test (.*?) \.\.\. FAILED',out)
    print(result,flush=True)
    return out

engine='exact-core-engine'
def harvest(rust,work,flags,stage,record):
    tree=work/'tree'
    restore(rust,tree)
    run_tests(tree,work,flags,stage,'stock_native',[engine,'--test','audit_p2p3_regressions','--test','scroll_speed_1250','--test','multi_window_1212'])
    module=tree/pkg/'src/input.rs'
    source=module.read_text()
    try:
        write(module,source+P('oracle/control_probe.rs').read_text())
        run_tests(tree,work,flags,stage,'stock_control',[engine,'--lib','--','ce_control_range_delivery'])
        assert not stage['stock_control']['exit'] and stage['stock_control']['passed']==1
    finally:
        write(module,source)
    capture(tree)
    trace=work/'traces.tsv'
    trace.unlink(missing_ok=True)
    os.environ['CE_INPUT_TRACE']=str(trace)
    out=run_tests(tree,work,flags,stage,'capture',[engine,'--lib','--test','audit_p2p3_regressions','--','local_drag','named_height_releases','reorder_drop','--test-threads=1'])
    assert not stage['capture']['exit'] and stage['capture']['passed']==4
    data=trace.read_text()
    cases=sorted(set(line.split('\t')[0] for line in data.splitlines()))
    assert len(cases)==4 and all('test '+case+' ... ok' in out for case in cases)
    stage['capture'].update(cases=cases,vectors=len(data.splitlines()))
    path=P('oracle/traces.tsv')
    if record: path.write_text(data)
    assert data==path.read_text()

if __name__=='__main__':
    from check import tree,work,flags
    harvest(tree,work,flags,{},True)

def exercise(rust,work,flags,abi,stage):
    tree=work/'tree'
    install(rust,tree,abi)
    args=[engine,'--test','audit_p2p3_regressions','--test','scroll_speed_1250','--test','multi_window_1212']
    run_tests(tree,work,flags,stage,'native_targets',args)
    out=run_tests(tree,work,flags,stage,'native_lib',[engine,'--lib'])
    stage['assigned_cases']=re.findall(r'test ((?:input::gesture_commit|routing_tests::local_drag|reorder::tests).*?) \.\.\. ok',out)
    run_tests(tree,work,'',stage,'worker',['exact-engine-worker'])
    run_tests(tree,work,'',stage,'engine',[engine])
    if stage['engine']['exit']:
        args=[engine,'--lib']
        for target in sorted((tree/pkg/'tests').glob('*.rs')):
            if target.stem!='contract': args+=['--test',target.stem]
        run_tests(tree,work,'',stage,'remaining',args)
        restore(rust,tree)
        run_tests(tree,work,'',stage,'stock_contract',[engine,'--test','contract'])
        install(rust,tree,abi)
    stage['passed']=all(not r['exit'] and r['passed'] for r in stage.values() if isinstance(r,dict) and 'exit' in r)
    if stage['native_lib']['exit'] or stage['worker']['exit'] or stage.get('remaining',{}).get('exit'):
        raise RuntimeError('integration failure in engine library, remaining targets or worker')
    assert len(stage['assigned_cases'])==5 and stage['worker']['passed']
    if stage['engine']['exit']:
        assert 'error[E0063]' in stage['engine']['diagnostics'] and stage['engine']['diagnostics']==stage['stock_contract']['diagnostics']

def bypass(work,flags,stage):
    tree=work/'tree'
    path=tree/pkg/'input-k/lib.rs'
    code=path.read_text()
    input_module=tree/pkg/'src/input.rs'
    installed=input_module.read_text()
    probes=[
        ('r#refuse','false','refused_revisions_live_and_end'),
        ('r#drain','0','command_only_drain_waits_while_a_scene_is_in_flight'),
        ('r#resolve','0','reveal_spacing_follows'),
        ('r#record','0','local_card_drop'),
        ('r#freeze','false','dialog_commands_follow_action_order'),
        ('r#take_parts','0','deltas_behind_fold_into_the_change'),
        ('r#active','false','local_card_drop'),
        ('ce_input_control','0','ce_control_range_delivery'),
        ('ce_input_text_control','15','secure_field_sites_mask'),
        ('ce_parse_core_gesture_commit','0','gesture_commit_core_parser'),
        ('ce_input_height_release_allowed','false','named_height_releases'),
        ('r#acquire','3','publication_visits_only_the_compositions_held'),
        ('ce_input_admit','4','local_card_drop'),
        ('ce_input_drag','4','local_preview_reaims'),
        ('ce_native_local_drop','5','local_card_drop'),
        ('ce_input_project_reorder','0','reorder_drop_validates'),
        ('ce_dispatch_native_reorder_drop','4','reorder_drop_validates'),
        ('ce_input_covered_path','0','a_list_mounted_under_a_covered_entry'),
        ('ce_report_scroll','0','native_scroll_range_keeps_adjusted_end'),
        ('ce_input_scroll_call','0','native_scroll_range_keeps_adjusted_end'),
        ('ce_collect_host_commands','0','reveal_spacing_follows'),
        ('ce_input_host_project','false','reveal_spacing_follows'),
        ('ce_input_secure_slot','false','secure_field_sites_mask'),
        ('ce_dispatch','4','local_card_drop'),
        ('ce_input_delivery_batch','0','local_card_drop'),
        ('ce_input_navigable','false','local_preview_reaims'),
        ('ce_input_reorder_target','false','reorder_drop_validates'),
        ('ce_input_mask','1','secure_field_sites_mask'),
    ]
    text=code
    for name,value,_ in probes:
        start=text.index('{',text.index('pub fn '+name+'('))+1
        text=text[:start]+f'\nif std::env::var("CE_BYPASS").as_deref()==Ok("{name}"){{return Ok({value});}}\n'+text[start:]
    cmd=['cargo','test','--offline','--locked','--target-dir',work/'native','--no-run','--message-format=json','-p',engine,
         '--lib','--test','audit_p2p3_regressions','--test','scroll_speed_1250']
    info=stage['bypass']=dict(command=' '.join(map(str,cmd)).replace(str(work)+'/',''),refused=[])
    try:
        write(input_module,installed+P('oracle/control_probe.rs').read_text())
        write(path,text)
        p=subprocess.run(cmd,cwd=tree,env=dict(os.environ,RUSTFLAGS=flags),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (work/'negative.log').write_text(p.stdout)
        assert not p.returncode,p.stdout[-1200:]
        rows=[json.loads(line) for line in p.stdout.splitlines() if line.startswith('{')]
        binaries={row['target']['name']:row['executable'] for row in rows if row.get('executable')}
        default=[*cmd[:4],'--target-dir',work/'default','--no-run','--message-format=json','-p',engine,'--lib']
        info['default_command']=' '.join(map(str,default)).replace(str(work)+'/','')
        p=subprocess.run(default,cwd=tree,env=dict(os.environ,RUSTFLAGS=''),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (work/'negative_default.log').write_text(p.stdout)
        assert not p.returncode,p.stdout[-1200:]
        rows=[json.loads(line) for line in p.stdout.splitlines() if line.startswith('{')]
        binaries['publisher']=next(row['executable'] for row in rows if row.get('executable') and row['target']['name']=='exact_core_engine')
        for name,_,case in probes:
            binary='exact_core_engine'
            if case.startswith('deltas_behind'): binary='publisher'
            if case.startswith('native_scroll'): binary='scroll_speed_1250'
            if case.startswith('named_height'): binary='audit_p2p3_regressions'
            for fault in ['',name]:
                q=subprocess.run([binaries[binary],case],cwd=tree/pkg,env=dict(os.environ,CE_BYPASS=fault),timeout=50,
                    stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
                if not fault: assert q.returncode==0 and '1 passed' in q.stdout,(name,q.stdout)
                else:
                    (work/(name+'.log')).write_text(q.stdout)
                    assert q.returncode and '1 failed' in q.stdout,(name,q.stdout[-900:])
            info['refused'].append([name,case])
            print('rejected',name,flush=True)
    finally:
        write(path,code)
        write(input_module,installed)
