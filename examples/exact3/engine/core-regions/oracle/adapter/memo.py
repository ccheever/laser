"""Keep foreign handles alive while K owns their indices and cache policy."""
from pathlib import Path


def install(lib, template, gated, components, replace):
    src=lib.read_text().replace('initializing: BTreeMap<u32, Value>', 'initializing: PendingSlots')
    src=src.replace('initializing: BTreeMap::new()', 'initializing: Default::default()')
    src=src.replace('cache: Vec<Option<(Value, BTreeSet<usize>)>>', '''entries: Vec<regions_k::ffi::CrProperty>,
        payloads: Vec<(Value, Vec<u64>)>''')
    src=src.replace('branch.to_string()', 'branch_key(branch)')
    lib.write_text(src+Path('oracle/adapter/pending.rs').read_text()+'''
fn branch_key(branch:usize)->String {
    let mut buf=[0;20];
    let n=regions_k::ffi::cr_decimal(branch as u64,&mut buf).unwrap();
    String::from_utf8(buf[..n as usize].to_vec()).unwrap()
}
''')
    replace(lib,'        let Some(index) = derive.checked_sub(self.props_start)', '                let prior = self.outer.reads()', '''
        let index=derive.wrapping_sub(self.props_start) as usize;
        let (len,captured,token)=match &self.props {
            Props::Captured(values)=>(values.len(),true,0),
            Props::Lazy{entries,..}=>(entries.len(),false,
                regions_k::ffi::cr_cached(entries,self.props_start,derive).unwrap())
        };
        let request=regions_k::ffi::cr_prop(self.props_start,derive,crate::count32(len)?,captured,token!=0,depth as u64).unwrap();
        match (&mut self.props,request) {
            (Props::Captured(values),1)=>Ok(Some(values[index].clone())),
            (Props::Lazy{payloads,..},2)=>{
                let (value,saved)=&payloads[token as u32 as usize-1];
                if let Some(cells)=self.outer.reads() {
                    replay_reads(cells,&saved[..(token>>32) as usize]);
                }
                Ok(Some(value.clone()))
            }
            (_,4)=>Err(Trap::CallDepth{pc}),
            (Props::Lazy{args,entries,payloads},3)=>{
''')
    replace(lib,"                let reads = match (prior, self.outer.reads())", "                Ok(Some(value))",'''
                let (reads,publish)=finish_reads(prior,self.outer.reads(),value.is_ok());
                if !publish {return Err(value.unwrap_err())}
                let value=value.unwrap();
                let ids=cell_ids(&reads);
                let mut saved=vec![0;ids.len()];
                assert!(regions_k::ffi::cr_freeze(&mut entries[index],crate::count32(payloads.len())?,&ids,&mut saved).unwrap());
                payloads.push((value.clone(),saved));
''')
    components.write_text(components.read_text().replace('cache: vec![None; self.row[2] as usize],',
        '''entries: vec![ffi::CrProperty::default(); self.row[2] as usize],
                payloads: Vec::new(),'''))
    for path in (template,components):
        path.write_text(path.read_text().replace('core::mem::take(&mut frame.initializing)', 'core::mem::take(&mut frame.initializing).publish()'))
    code=gated.read_text().replace('use alloc::collections::BTreeMap;', '')
    code=code.replace('initializing: BTreeMap<u32, Value>', 'initializing: crate::PendingSlots')
    code=code.replace('initializing: BTreeMap::new()', 'initializing: Default::default()')
    code=code.replace('Ok(init.initializing)', 'Ok(init.initializing.publish())')
    gated.write_text(code)
    replace(template, '            let mut last_expr: Option<(exact_plan::Code, Value)>',
            '                let v = exact_core_eval::one_nan(', '''
            let mut last=regions_k::ffi::CrExpression::default();
            let mut payload=None;
            for &idx in indices {
                let (field,(bid,body))=&fields[idx];
                let expr=p.binding(*bid).expr;
                let action=regions_k::ffi::cr_binding(false,last.loaded,last.offset,last.len,expr.offset,expr.len).unwrap();
                if action==1 {
                    emit(*field,payload.as_ref().unwrap())?;
                    continue;
                }
''')
    code=template.read_text().replace('last_expr = Some((expr, v));','''if regions_k::ffi::cr_publish(&mut last,action,true,expr.offset,expr.len).unwrap() {
                    payload=Some(v);
                }''')
    code=code.replace('let mut last_expr: Option<(exact_plan::Code, Option<Value>)> = None;', '''let mut last=regions_k::ffi::CrExpression::default();
                    let mut payload:Option<Value>=None;''')
    code=code.replace('let prior=last_expr.as_ref().map(|(e,_)|*e).unwrap_or_default();','')
    code=code.replace('last_expr.is_some(),prior.offset,prior.len','last.loaded,last.offset,last.len')
    code=code.replace('last_expr.as_ref().unwrap().1.clone()', 'payload.clone()')
    code=code.replace('last_expr = Some((expr, v.clone()));','')
    code=code.replace('                                value\n                                    .and_then(|value| {','''                                if regions_k::ffi::cr_publish(&mut last,op,value.is_ok(),expr.offset,expr.len).unwrap(){
                                    payload=value.as_ref().unwrap().clone();
                                }
                                value
                                    .and_then(|value| {''')
    assert 'last_expr' not in code and code.count('ffi::cr_publish(')==2
    template.write_text(code)
