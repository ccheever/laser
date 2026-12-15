"""Install only in the throwaway copy made by the lead's stock helper."""
from pathlib import Path
import os, shutil
work=Path.cwd()
tree=work/'tree'
assert (tree/'.cli-scratch-copy').exists()
src=tree/'contract/cli/src'
original=Path(os.environ['RUST_TREE'])/'contract/cli/src'
here=Path(__file__).resolve().parent
shutil.copyfile(here/'plan.rs',src/'bake_loan.rs')
(src/'lib.rs').write_text((original/'lib.rs').read_text()+'\nmod bake_loan;\n')
for name in ['activities','midi']:
    (src/(name+'.rs')).write_text((here/'shape.rs').read_text().replace('MODULE',name))
shutil.copyfile(here/'deps.rs',src/'bake_deps.rs')
with (src/'lib.rs').open('a') as f:
    f.write('mod bake_deps;\n')

def replace(path,start,end,new):
    s=(original/path).read_text()
    i=s.index(start)
    j=s.index(end,i) if end else len(s)
    (src/path).write_text(s[:i]+new+s[j:])

replace('bake/facts.rs','pub(super) fn resources_reading_clock',None,'''
pub(super) fn resources_reading_clock(plan: &Plan, flags: &[bool]) -> Vec<bool> {
    let mut dst=vec![0;plan.resources.len()];
    let n=cli_k::cli_resources_reading_clock(&crate::bake_deps::pack(plan,flags), &mut dst).unwrap();
    assert_eq!(n,dst.len() as i64);
    dst.into_iter().map(|x|x!=0).collect()
}
''')
replace('bake/mod.rs','fn resource_reads_store_dep(', '#[cfg(test)]\nmod tests', '''
fn resource_reads_store_dep(plan: &Plan, index: usize, flags: &[bool]) -> bool {
    let mut dst=vec![0;plan.resources.len()];
    let n=cli_k::cli_bake_reads_store(&crate::bake_deps::pack(plan,flags), &mut dst).unwrap();
    assert_eq!(n,dst.len() as i64);
    dst[index]!=0
}

fn resource_deps_ready(plan: &Plan, row: &exact_plan::ResourcesRow, flags: &[bool]) -> bool {
    let index=plan.resources.iter().position(|r|std::ptr::eq(r,row)).unwrap();
    let mut dst=vec![0;plan.resources.len()];
    let n=cli_k::cli_bake_deps_ready(&crate::bake_deps::pack(plan,flags), &mut dst).unwrap();
    assert_eq!(n,dst.len() as i64);
    dst[index]!=0
}
''')
shutil.copyfile(here/'facts.rs',src/'bake_host.rs')
with (src/'lib.rs').open('a') as f:
    f.write('mod bake_host;\n')
facts=src/'bake/facts.rs'
clock=facts.read_text().split('pub(super) fn resources_reading_clock')[1]
facts.write_text((here/'answers.rs').read_text()+'\npub(super) fn resources_reading_clock'+clock)
shutil.copyfile(here/'lint_loan.rs',src/'lint_loan.rs')
shutil.copyfile(here/'lint.rs',src/'bake_lint.rs')
with (src/'lib.rs').open('a') as f:
    f.write('mod lint_loan;\n')
shutil.copyfile(here/'tree_loan.rs',src/'tree_loan.rs')
with (src/'lib.rs').open('a') as f:
    f.write('mod tree_loan;\n')
replace('bake/tree.rs','    pub(super) fn new(', '    fn alloc(', (here/'tree.rs').read_text())
shutil.copyfile(here/'measure_loan.rs',src/'measure_loan.rs')
with (src/'lib.rs').open('a') as f:
    f.write('mod measure_loan;\n')
replace('bake/layout.rs','struct TextLeaf {', 'fn lower_dim(', (here/'measure.rs').read_text())

# Keep the original value evaluation, query and projection code in place.
# K supplies the order of effects including empty lists and cache barriers.
session=src/'bake/mod.rs'
s=session.read_text()
a=s.index('        let mut settled =')
b=s.index('                let res_name =',a)
c=s.index('            if !progress {',b)
e=s.index('        // 6. Evaluate root derives',c)
body=''.join(line for line in s[b:c].splitlines(True) if line.strip() not in ('settled[i] = true;', 'progress = true;'))
s=s[:a]+'''
        let each:Vec<_>=plan.resources.iter().map(|r|r.each.len!=0).collect();
        let mut schedule=vec![0;8*n_res];
        let count=cli_k::cli_bake_schedule(&crate::bake_deps::pack(&plan,&each),&mut schedule).unwrap();
        let resolved_locale=resolved_locale(&plan,&eval.slots);
        let mut last=0;
        for pair in schedule[..usize::try_from(count).unwrap()].chunks_exact(8){
                let round=u32::from_le_bytes(pair[..4].try_into().unwrap());
                let i=u32::from_le_bytes(pair[4..].try_into().unwrap()) as usize;
                if round==0 {
                    eval.resources[i]=Some(Value::list(Vec::new()));
                    continue;
                }
                if round!=last {
                    eval.cached_derives.borrow_mut().fill(None);
                    last=round;
                }
                let row=&plan.resources[i];
'''+body+'''
        let mut provenance=vec![0;n_res];
        let n=cli_k::cli_bake_store_closure(&crate::bake_deps::pack(&plan,&resource_reads_store), &mut provenance).unwrap();
        assert_eq!(n,n_res as i64);
        resource_reads_store=provenance.into_iter().map(|x|x!=0).collect();

'''+s[e:]
a=s.index('fn check_finite_args(')
b=s.index('fn resource_reads_store_dep(',a)
session.write_text(s[:a]+'''
fn check_finite_args(name: &str, args: &[Value]) -> Result<(), BakeRunError> {
    let mut dst=[0;64];
    let n=cli_k::cli_bake_check_finite_args(&Value::list(args.to_vec()).to_bytes(),&mut dst).unwrap();
    if n==0 {return Ok(());}
    Err(BakeRunError::Data {resource:name.into(),error:DataError::BadArguments(String::from_utf8(dst[..usize::try_from(n).unwrap()].to_vec()).unwrap())})
}
'''+s[b:])
shutil.copyfile(here/'walk_loan.rs',src/'walk_loan.rs')
with (src/'lib.rs').open('a') as f:
    f.write('mod walk_loan;\n')
s=session.read_text()
a=s.index('    pub(crate) fn preorder_ids(')
b=s.index('    pub(crate) fn roots(',a)
session.write_text(s[:a]+'''
    pub(crate) fn preorder_ids(&self)->Vec<ViewId>{
        let loan=crate::walk_loan::forest(self,self.sites.keys().copied());
        let mut dst=vec![0;loan.len()];
        let n=cli_k::cli_bake_preorder_ids(&loan,&mut dst).unwrap();
        dst[..usize::try_from(n).unwrap()].chunks_exact(4).map(|x|u32::from_le_bytes(x.try_into().unwrap())).collect()
    }
'''+s[b:])

def loan(name):
    shutil.copyfile(here/(name+'.rs'),src/(name+'.rs'))
    with (src/'lib.rs').open('a') as f:
        f.write('mod '+name+';\n')

loan('frame_loan')
tree_rs=src/'bake/tree.rs'
s=tree_rs.read_text()
a=s.index('        match r.kind {',s.index('    fn emit_region('))
b=s.index('    fn emit_node(',a)
s=s[:a]+(here/'frames.rs').read_text()+'\n'+s[b:]
a=s.index('        let Ok(Value::List(items))',s.index('    fn emit_list_children('))
tree_rs.write_text(s[:a]+'''
        let mut children=Vec::new();
        if let Ok(subject)=self.eval.eval_in(self.plan,r.subject,frames) {
            self.expand_frames(region_id,frames,tuple,&subject,true,&mut children);
        }
        children
    }
}
''')
loan('dimension_loan')
layout_rs=src/'bake/layout.rs'
s=layout_rs.read_text()
layout_rs.write_text(s[:s.index('fn lower_dim(')]+(here/'dimension.rs').read_text()+'\n'+s[s.index('fn lower_overflow('):])

loan('scope_loan')
s=session.read_text()
a=s.index('    fn component_arg(')
b=s.index('\n}',a)
s=s[:a]+(here/'scope.rs').read_text()+s[b:]
a=s.index('    fn cut(')
b=s.index('\n}',a)
session.write_text(s[:a]+(here/'scope_read.rs').read_text()+s[b:])

s=session.read_text()
a=s.index('    fn resource(&mut self,')
b=s.index('    fn executable(',a)
session.write_text(s[:a]+'''
    fn resource(&mut self,index:u32,part:ResourcePart,_pc:usize)->Result<Value,Trap>{
        self.read_part(index as usize,part as u8)
    }
    fn resource_failure(&mut self,index:usize,_pc:usize)->Result<Value,Trap>{self.read_part(index,9)}
    fn mutation(&mut self,index:usize,_failed:bool,_pc:usize)->Result<Value,Trap>{self.read_part(index,10)}
    fn mutation_failure(&mut self,index:usize,_pc:usize)->Result<Value,Trap>{self.read_part(index,11)}
'''+s[b:]+'\n'+(here/'resource_loan.rs').read_text()+(here/'resource.rs').read_text())

loan('slot_loan')
s=tree_rs.read_text()
a=s.index('                    let found = frames')
b=s.index('                    if let Some((use_idx, Some(fill_arm)))',a)
tree_rs.write_text(s[:a]+'''
                    let input=crate::slot_loan::pack(frames,sl.def.0);
                    let mut d=[0;8];
                    let found=match cli_k::cli_tree_slot(&input,&mut d).unwrap(){
                        0=>None,
                        8=>{
                            let pos=u32::from_le_bytes(d[..4].try_into().unwrap());
                            let arm=u32::from_le_bytes(d[4..].try_into().unwrap());
                            Some((pos as usize,(arm!=u32::MAX).then_some(ArmsId(arm))))
                        }
                        _=>panic!("invalid K slot"),
                    };
'''+s[b:])

s=layout_rs.read_text()
a=s.index('    let leaf_sizing = match node.node_type')
b=s.index('    let mut size = [',a)
c=s.index('    if node.node_type == NodeType::Canvas',b)
e=s.index('    let dir = match',c)
layout_rs.write_text(s[:a]+s[b:c]+(here/'leaf.rs').read_text()+s[e:])

# The eval loan is the sole copy of settled Values. Publication replaces
# the four session flag vectors with an opaque K-produced table.
loan('catalog_loan')
s=session.read_text()
a=s.index('    resources: Vec<Option<Value>>,')
b=s.index('    bake_warnings:',a)
s=s[:a]+'''    catalog: Vec<u8>,
    resource_args: Vec<Option<Vec<Value>>>,
'''+s[b:]
a=s.index('        let resources = eval.resources.clone();')
b=s.index('        let mut session = Self {',a)
s=s[:a]+'''        let input=crate::catalog_loan::publish(&plan,[&resource_is_placeholder,&resource_reads_store,&resource_draws_entropy,&eval.pending_resources]);
        let mut catalog=vec![0;input.len()];
        let n=cli_k::cli_bake_catalog(&input,&mut catalog).unwrap();
        catalog.truncate(usize::try_from(n).expect("invalid publication"));
'''+s[b:]
a=s.index('            resources,',s.index('        let mut session = Self {'))
b=s.index('            bake_warnings,',a)
s=s[:a]+'''            catalog,
            resource_args,
'''+s[b:]
s=s.replace('self.eval.resources[i] = Some(val.clone());\n                self.resources[i] = Some(val);','self.eval.resources[i] = Some(val);')
a=s.index('    pub(crate) fn pending(&self)')
b=s.index('    pub(crate) fn bake_warnings',a)
s=s[:a]+(here/'catalog.rs').read_text()+s[b:]
s=s.replace('resources_reading_clock(&self.plan, &self.resource_is_placeholder)',
            'resources_reading_clock(&self.plan, &self.catalog_request(3,"").into_iter().map(|x|x!=0).collect::<Vec<_>>())')
session.write_text(s)

loan('fragment_loan')
s=layout_rs.read_text()
a=s.index('fn walk_fragments(')
b=s.index('/// Lay out',a)
s=s[:a]+(here/'fragments.rs').read_text()+'\n'+s[b:]
s=s.replace('let mut key_to_view: HashMap<NodeKey, u32> = HashMap::new();','let mut key_to_view = Vec::new();')
s=s.replace('key_to_view: &mut HashMap<NodeKey, u32>', 'key_to_view: &mut Vec<(NodeKey,u32)>')
s=s.replace('key_to_view.insert(key, view);','key_to_view.push((key, view));')
a=s.index('    walk_fragments(')
b=s.index('    Ok(())',a)
layout_rs.write_text(s[:a]+'''    publish_fragments(session.arena(),accepted.root,&key_to_view,frames);
'''+s[b:])

# Keep the index exactly as K published it. Only the query header changes.
s=tree_rs.read_text()
a=s.index('    children_by_parent:')
b=s.index('\n}',a)
s=s[:a]+'    index: Vec<u8>,'+s[b:]
a=s.index('    fn init_arm_slots(')
b=s.index('    fn collect_children(',a)
s=s[:a]+'''    fn init_arm_slots(&mut self, arm: ArmsId, frames: &mut Vec<BakeFrame>) {
        for word in self.members(1,None,Some(arm)).chunks_exact(4) {
            let sid=SlotsId(u32::from_le_bytes(word.try_into().unwrap()));
            let s=self.plan.slot(sid);
            if let Ok(v)=self.eval.eval_in(self.plan,s.init,frames) {
                if let Some(top)=frames.last_mut(){top.slots_mut().insert(sid.0,v);}
            }
        }
    }

'''+s[b:]
a=s.index('        let items = self',s.index('    fn collect_children('))
b=s.index('            match item {',a)
s=s[:a]+'''        let items=self.members(0,parent,arm);
        let mut out=Vec::with_capacity(items.len()/8);
        for item in items.chunks_exact(8).map(Self::child) {
'''+s[b:]
a=s.index('        let Some(region_id) = self',s.index('    fn emit_list_children('))
b=s.index('        let r = self.plan.region(region_id);',a)
tree_rs.write_text(s[:a]+'''        let owner=self.members(2,Some(node_id),None);
        if owner.is_empty(){return self.collect_children(Some(node_id),arm,frames,tuple);}
        let region_id=RegionsId(u32::from_le_bytes(owner.try_into().unwrap()));
'''+s[b:])

s=session.read_text().replace('cached_derives: RefCell<Vec<Option<Value>>>','cached_derives: RefCell<DeriveLoan>')
s=s.replace('cached_derives: RefCell::new(vec![None; plan.derives.len()])','cached_derives: RefCell::new(DeriveLoan::new(plan.derives.len()))')
s=s.replace('cached_derives.borrow_mut().fill(None);','cached_derives.borrow_mut().reset();')
a=s.index('        if let Some(Some(v)) = self.cached_derives')
b=s.index('        let steps =',a)
s=s[:a]+'''        let d = &plan.derives[index];
        if let Some(v)=self.cached_derives.borrow_mut().get(index,d.owner.is_some()){return Ok(v);}
'''+s[b:]
a=s.index('        if d.owner.is_none()',a)
b=s.index('        Ok(v)',a)
s=s[:a]+'''        self.cached_derives.borrow_mut().publish(index,d.owner.is_some(),&v);
'''+s[b:]
a=s.index('        if row.owner.is_none()',s.index('    fn derive(&mut self'))
b=s.index('        let steps =',a)
s=s[:a]+'''        if let Some(v)=self.state.cached_derives.borrow_mut().get(i,row.owner.is_some()){return Ok(v);}
'''+s[b:]
a=s.index('        if row.owner.is_none()',a)
b=s.index('        Ok(val)',a)
s=s[:a]+'''        self.state.cached_derives.borrow_mut().publish(i,row.owner.is_some(),&val);
'''+s[b:]
session.write_text(s+'\n'+(here/'memo.rs').read_text())

loan('text_loan')
s=layout_rs.read_text()
s=s.replace('use exact_kernel_style::mono_text::{AxisOffer, FromStyleRows as _, Monospace, Paragraph, TextRun};','')
a=s.index('            let mut resolved = node.style.clone();',s.index('fn make_leaf('))
b=s.index('        }',s.index('Rc::new(TextLeaf',a))
s=s[:a]+'''            Rc::new(TextLeaf { input: crate::text_loan::pack(&text,node.style,em,false) })
'''+s[b:]
a=s.index('                let mut resolved = node.style.clone();',s.index('fn make_leaf('))
b=s.index('            } else {',s.index('Rc::new(TextLeaf',a))
layout_rs.write_text(s[:a]+'''                let textarea=node.props.str(PropId::SemanticTag)==Some("textarea");
                Rc::new(TextLeaf { input: crate::text_loan::pack(&text,node.style,em,textarea) })
'''+s[b:])
