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
                    eval.reset();
                    last=round;
                }
                let row=&plan.resources[i];
'''+body+'''
        let flags=invoke(cli_k::cli_bake_flags,observations.request(0),n_res);
        let readers:Vec<_>=flags.into_iter().map(|x|x!=0).collect();
        let mut provenance=vec![0;n_res];
        let n=cli_k::cli_bake_store_closure(&crate::bake_deps::pack(&plan,&readers), &mut provenance).unwrap();
        assert_eq!(n,n_res as i64);
        for (i,v) in provenance.into_iter().enumerate(){observations.set(i,1,v!=0);}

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
s=s[:a]+'''        for (i,v) in eval.pending_column().into_iter().enumerate(){observations.set(i,3,v);}
        let flags=invoke(cli_k::cli_bake_flags,observations.request(1),4*n_res);
        let input=crate::catalog_loan::rows(&plan,&flags);
        let mut catalog=vec![0;input.len()];
        let n=cli_k::cli_bake_catalog_entry(&input,&mut catalog).unwrap();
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
                frames.bind(4,sid.0,v);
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

# Loan only the VM objects. K selects the handle and caller prefix.
import re
s=session.read_text()
a=s.index('#[derive(Clone)]\npub(super) enum BakeFrame')
b=s.index('impl BakedSession {',a)
s=s[:a]+(here/'eval.rs').read_text()+(here/'lease.rs').read_text()+(here/'live.rs').read_text()+s[b:]
a=s.index('        let mut eval = BakeEval {')
b=s.index('        // 1. Initialize',a)
s=s[:a]+'''        let mut eval=BakeEval::new(&plan,&options,routes,derives);
'''+s[b:]
s=s.replace('s.init, &[])','s.init, &LiveFrames::default())').replace('.expr, &[])','.expr, &LiveFrames::default())')
s=s.replace('&eval.resources,','&eval.snapshot(),')
s=s.replace('eval.resources[i]=Some(Value::list(Vec::new()));','eval.put(i,Some(Value::list(Vec::new())),0,None);')
s=s.replace('eval.cached_derives.borrow_mut().fill(None);','eval.reset();')
def resource_write(m):
    value,other,pending,current,failure=m.groups()
    flags=int(pending=='true')+2*int(current=='true')
    return f'eval.put(i,{value},{flags},{failure or "None"});'+other
s,count=re.subn(r'eval\.resources\[i\] = (.*?);(.*?)\s*eval\.pending_resources\[i\] = (true|false);\s*eval\.current_resources\[i\] = (true|false);(?:\s*eval\.failed_resources\[i\] = (.*?);)?',resource_write,s,flags=re.S)
assert count==9,count
a=s.index('    epoch_at_zero:',s.index('pub(crate) struct BakedSession'))
b=s.index('    eval: BakeEval',a)
s=s[:a]+s[b:]
a=s.index('            epoch_at_zero: options.epoch_at_zero,')
b=s.index('            eval,',a)
s=s[:a]+s[b:]
a=s.index('    #[cfg(test)]\n    pub(crate) fn set_viewport')
b=s.index('    pub(crate) fn plan(',a)
s=s[:a]+(here/'turn.rs').read_text()+s[b:]
s=s.replace('if (self.root_font_size - 16.0)', 'let font=f32::from_bits(word(&self.eval.state.borrow(),40));\n        if (font - 16.0)').replace('tree.set_root_font_size(self.root_font_size)','tree.set_root_font_size(font)')
session.write_text(s)

s=tree_rs.read_text().replace('use super::{BakeEval, BakeFrame};','use super::{BakeEval, LiveFrames};')
s=s.replace('Vec<BakeFrame>','LiveFrames').replace('let mut frames = Vec::new();','let mut frames = LiveFrames::new(self.eval);')
a=s.index('                    let mut args = HashMap::new();')
b=s.index('                    self.init_arm_slots(def.arm',a)
s=s[:a]+'''                    let slot_arm=self.plan.use_frame(cid).and_then(|uf|uf.slot_arm);
                    let mut child=frames.clone();
                    child.add([3,u.def.0,carrier_region,slot_arm.map_or(!0,|a|a.0),0]);
                    for (arg_idx,arg_id) in u.args.iter().enumerate(){
                        let arg=self.plan.arg(arg_id);
                        if let Some(prop_id)=def.props.iter().nth(arg_idx){
                            child.arg(prop_id.0,arg.expr);
                            if let Ok(v)=self.eval.eval_in(self.plan,arg.expr,frames){
                                child.bind(6,prop_id.0,v);
                            }
                        }
                    }
                    let frames=&mut child;
'''+s[b:]
a=s.index('                    let found = frames')
b=s.index('                        let children =',a)
s=s[:a]+'''                    if let Some(i)=frames.query(9,sl.def.0,!0) {
                        let Some(arm)=frames.query(10,i as u32,!0) else {continue;};
                        let fill_arm=ArmsId(arm as u32);
                        let mut caller_frames=frames.prefix(i as u32);
'''+s[b:]
tree_rs.write_text(s)

# Frame reads and fit-content use the same published K table.
s=session.read_text().replace('frames: HashMap<ViewId, Frame>,','frames: Projection,')
s=s.replace('frames: HashMap::new(),','frames: Projection::new(),')
s=s.replace('self.frames.clear();','self.frames=Projection::new();')
s=s.replace('layout::compute_layout(&self.tree', 'layout::compute_projected(&self.tree')
s=s.replace('self.frames.get(&id).copied().unwrap_or_default()', 'self.frames.frame(id)')
session.write_text(s+'\n'+(here/'projection.rs').read_text())
s=layout_rs.read_text().replace('frames: &mut HashMap<u32, Frame>', 'frames: &mut super::Projection')
s=s.replace('let mut frames = HashMap::new();','let mut frames = super::Projection::new();')
s=s.replace('frames.get(&child).map_or(0.0, |f| f.height)','frames.frame(child).height')
s=s.replace('compute_layout(', 'compute_projected(').replace('compute_layout_with_text(', 'compute_projected_with_text(')
s=s.replace('pub fn compute_projected(', 'pub(super) fn compute_projected(').replace('pub fn compute_projected_with_text(', 'fn compute_projected_with_text(')
layout_rs.write_text(s.replace('use std::collections::HashMap;','')+'\n'+(here/'layout_api.rs').read_text())

# Stage sites at entry, before recursive binding evaluation. The old
# projection stays available until the kernel accepts the entire batch.
s=tree_rs.read_text().replace('use std::collections::HashMap;','')
s=s.replace('pub(super) ops: Vec<Op>,','pub(super) ops: crate::batch_loan::Batch,')
a=s.index('    next_id: ViewId,')
b=s.index('    pub(super) journal:',a)
s=s[:a]+'    pub(super) projection: super::Projection,\n'+s[b:]
a=s.index('    fn alloc(')
b=s.index('    pub(super) fn build_roots',a)
s=s[:a]+s[b:]
s=s.replace('let id = self.alloc();','let id=self.projection.edit(1,node_id.0,&[]);')
s=s.replace('self.roots.push(root);','')
s=s.replace('        self.sites.insert(id, node_id);','')
tree_rs.write_text(s)

s=session.read_text()
a=s.index('    roots: Vec<ViewId>,')
b=s.index('    journal: Vec<String>',a)
s=s[:a]+s[b:]
s=s.replace('            roots: Vec::new(),\n            sites: HashMap::new(),\n','')
a=s.index('        let mut tree = StyleTree::new();',s.index('    fn project('))
b=s.index('        self.tree = tree;',a)
e=s.index('        self.journal = builder.journal;',b)
s=s[:a]+'''        let mut tree = StyleTree::new();
        let applied = (|| -> Result<(),BakeRunError> {
'''+s[s.index('        let font=',a):b]+'''            Ok(())
        })();
        let published=builder.projection.edit(3,applied.is_ok() as u32,&self.frames.0);
        if published==0 {
            return applied.and(Err(BakeRunError::Eval("invalid projection".into())));
        }
        applied?;
        self.tree=tree;
        self.frames=builder.projection;
'''+s[e:]
s=s.replace('self.sites.keys().copied()', '1..=word(&self.frames.0,0)')
s=s.replace('self.roots.clone()', 'self.frames.request(5,0,&[]).chunks_exact(4).map(|p|word(p,0)).collect()')
s=s.replace('self.sites.get(&view).copied()', '''let site=word(&self.frames.request(4,view,&[]),0);
        (site!=u32::MAX).then_some(NodesId(site))''')
session.write_text(s.replace('use std::collections::{BTreeSet, HashMap};',''))
loan('batch_loan')
s=session.read_text().replace('tree.apply(&builder.ops)', 'tree.apply(&materialize(&mut builder).map_err(BakeRunError::Kernel)?)')
session.write_text(s+'\n'+(here/'batch.rs').read_text())

s=session.read_text()
a=s.index('        let mut resource_is_placeholder =')
b=s.index('        let mut bake_warnings:',a)
s=s[:a]+'''        let mut observations=crate::catalog_loan::Observations::new(
            plan.resources.iter().map(|r|r.reader || exact_plan::runner_owned_source(plan.str(r.source))),n_res);
'''+s[b:]
for column,field in enumerate(('resource_is_placeholder','resource_reads_store','resource_draws_entropy')):
    for value in ('true','false'):
        s=s.replace(f'{field}[i] = {value};',f'observations.set(i,{column},{value});')
session.write_text(s)

# These read-only accessors expose the kernel's private provider rows only
# in the scratch adapter. Its published Rust tests and methods are intact.
loan('computed_loan')
kernel=tree/'kernel/style/src/style_tree.rs'
with kernel.open('a') as f:
    f.write('\n'+(here/'style_access.rs').read_text())
s=layout_rs.read_text()
a=s.index('    let dir = match node.computed_row(')
b=s.index('    let is_block_button',a)
s=s[:a]+s[b:]
s=s.replace('fn lower_style(node:', 'fn lower_style(dir: el::Direction, node:')
s=s.replace('    let em = node.computed_row(StyleId::FontSize, |s| s.font_size);','')
s=s.replace('fn make_leaf(tree:', 'fn make_leaf(em: f32, tree:').replace('make_leaf(tree, &node)', 'make_leaf(em, tree, &node)')
s=s.replace('let style = lower_style(&node,','let (dir, em) = computed(tree, &node);\n        let style = lower_style(dir, &node,')
assert 'node.computed_row(' not in s
layout_rs.write_text(s+'\n'+(here/'computed.rs').read_text())
