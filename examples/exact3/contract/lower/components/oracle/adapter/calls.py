"""Replace decision points, leaving the live builder in the host."""
from pathlib import Path
here=Path(__file__).resolve().parent

def install_calls(code,replace):
    def section(name):
        return (here/(name+'.rs')).read_text()
    code=code.replace('            let mut props = Vec::with_capacity(c.props.len());',
        section('declare')+'            let mut props = Vec::with_capacity(c.props.len());')
    code=replace(code,'                let id = if !matches!(pty,','                    let ty = self.ty_id(pty)?;',
        '                let id = if layout[1+pi]==1 {\n')
    code=replace(code,'            let range = DerivesRange {', '            // Slice-B', '''
            let name_id=self.b.str(&def_name);
            let mut definition=[0;5];
            assert_eq!(cl_ffi::ffi::cl_components_plan_def(name_id.0,arm.0,instance,start,
                self.b.plan().derives.len() as u32,&mut definition).unwrap(),1);
            let arm=exact_plan::ArmsId(definition[1]);
            let instance=definition[4];
            let range=DerivesRange{start:definition[2],len:definition[3]};
            let id=self.b.component_def(&def_name,arm,range);
            assert_eq!(definition[0],name_id.0);
''')
    code=replace(code,'            // Slice-B framed declarations:', '            let slots_start =','')
    code=code.replace('let aid = if let contract_types::Ty::Action(Some(param_tys)) = &ct.props[pi] {',
        '''let aid = if layout[1+pi]==2 {
                    let contract_types::Ty::Action(Some(param_tys))=&ct.props[pi] else {unreachable!()};''')
    code=code.replace('            for &di in &def.derives {\n',section('bodies'),1)
    code=code.replace('            for (si, s) in c.states.iter().enumerate() {\n                let code',
        '''            while matches!(pending.peek(),Some(j) if j[0]==2){
                let si=pending.next().unwrap()[1] as usize;
                let s=&c.states[si];
                let code''')
    code=code.replace('            for &di in &def.derives {',
        '''            while matches!(pending.peek(),Some(j) if j[0]==3){
                let di=pending.next().unwrap()[1] as usize;''')
    code=code.replace('            for (ai, a) in c.actions.iter().enumerate() {\n                let mut inner',
        '''            while matches!(pending.peek(),Some(j) if j[0]==4){
                let ai=pending.next().unwrap()[1] as usize;
                let a=&c.actions[ai];
                let mut inner''')
    code=code.replace('let scope = self.types.component_scope(c, ct);',
        'let mut loan=ComponentScope::new(self.types,c,ct,&[]); let scope=loan.native.clone();')
    code=replace(code,'                let mut inner = scope.clone();', '                    let at: u16 = crate::operand(pi, p.span,', """
                let Some(inner)=loan.action(ai) else {
                    let pi=usize::from(u16::MAX)+1;
                    let p=&a.params[pi];
""")
    code=code.replace('let at: u16 = crate::operand(pi, p.span,','let _at: u16 = crate::operand(pi, p.span,')
    code=replace(code,'                    let ty = ct.actions[ai][pi].clone();',
        '                self.action_body(def.local_actions[ai]', '                    unreachable!()\n                };\n')
    code=code.replace('let mut body_view = if def.context.a11y_merged {',
        '''let view_job=pending.next().unwrap();
            assert_eq!(view_job[0],5);
            let mut body_view = if view_job[1]==1 {''').replace(
        '} else if crate::a11y_merge::needs_pass(&c.view) {','} else if view_job[1]==2 {')
    code=replace(code,'            let outer_arm_owners =', '            self.swap_mappings(&mut tables);','''
            let outer=self.sharing.svg_arm_owners.body.replace((def.id.0,def.instance));
            let result=self.nodes(view_ref,None,Some(def.arm),&scope,0,None);
            self.sharing.svg_arm_owners.body=outer;
            result?;
''')
    code=replace(code,'        let Some(def) = self.components.defs.get(&(name.to_owned(), context))',
        '            let unit = self.b.constant(&Value::Unit);',section('use'))
    code=code.replace('if !action_bindings.is_empty() || slot_arm.is_some() {','if jobs[0]&2!=0 {')
    code=code.replace('self.sites.as_mut().filter(|sites| sites.capture_uses)','self.sites.as_mut().filter(|_| jobs[0]&4!=0)')
    code=replace(code,'            let end = sites.extents.get(&span)', '        }\n        Ok(())',
        '            sites.component_uses.push(mapped.expect("mapped component site"));\n')
    return replace(code,'        let Some(def) = self.components.active_def else {','#[cfg(test)]\n#[path',section('slot'))

def transforms(code):
    tx=here.parents[2]/'transforms/oracle/adapter'
    util=(tx/'projection.rs').read_text()
    util=util[util.index('pub(crate) fn entry_size'):util.index('pub fn text')]
    tree=(tx/'tree.rs').read_text().replace('crate::projection::','super::component_pool::').replace('cl_ffi::','cl_ffi::ffi::')
    merge=(tx/'a11y_merge.rs').read_text().replace('crate::projection::','super::component_pool::').replace('crate::tx_tree::','super::tx_tree::')
    merge=merge.replace('use crate::{\n    tx_tree::{index, visit_mut, Tree},\n    LowerError,\n};',
                        'use super::tx_tree::{index, visit_mut, Tree};\nuse crate::LowerError;').replace('use cl_ffi::*;', 'use cl_ffi::ffi::*;')
    return code.replace('crate::a11y_merge::','component_merge::')+(
        '\nmod component_pool {\n'+util+'\n}\nmod tx_tree {\n'+tree+'\n}\nmod component_merge {\n'+merge+'\n}\n')

def install_regions(code,replace):
    code=replace(code,'        let subject = self.expr_code(cond, scope, locals)?;','\n    }','''
        let (arms,inner,_,previous)=self.region_jobs(0,tag,cond,None,"",None,span,parent,arm,order,scope,locals,svg_limit)?;
        Ok((arms[0],arms[1],inner,previous))''')
    code=replace(code,'        let (subject, list_ty) = self.origin_subject','\n    }','''
        let (arms,inner,_,previous)=self.region_jobs(1,tag,list,Some(key),var,index,span,parent,arm,order,scope,locals,None)?;
        Ok((arms[0],inner,previous))''')
    code=replace(code,'        let (code, subject_ty) = self.typed_code','\n    }','''
        let (arms,inner,other,_)=self.region_jobs(2,tag,subject,None,var,None,span,parent,arm,order,scope,locals,None)?;
        Ok((arms[0],arms[1],inner,other.unwrap()))''')
    code=replace(code,'        // When has no runtime key.', '        self.b.constant(&value)','''
        use crate::keyframes::Limit;
        let kind=match limit{None=>0,Some(Limit::Visits)=>1,Some(Limit::Depth)=>2,Some(Limit::Bytes)=>3};
        let mut bytes=[0;256];
        let span=cond.span();
        let n=cl_ffi::ffi::cl_sharing_key(kind,span.line as u32,span.col as u32,&mut bytes).unwrap();
        let value=if n==0 {exact_plan::Value::Unit}else{
            exact_plan::Value::str(std::str::from_utf8(&bytes[..n as usize]).unwrap())
        };
''')
    return code.replace('    pub(super) fn when_key(', (here/'regions.rs').read_text()+'\n    pub(super) fn when_key(')

def install_policy(code,replace):
    code=replace(code,"fn expr_reads<'a>",'fn initial_reads', (here/'view_reads.rs').read_text())
    code=replace(code,'    use crate::{\n        tags::{self, AttrTarget},','\n}', '''
    literal_facts(c,types,file,family_tokens,style_rows,|mode,flags,family|
        cl_ffi::ffi::cl_components_literal(mode,flags,family).unwrap())''')
    code=replace(code,'        let all_retained = contexts.iter()', '            let types = crate::components_frames::project_types', (here/'converge.rs').read_text())
    return code+'\n'+(here.parent/'literal.rs').read_text().replace('Node::walk(&c.view)','crate::components::view_projection(c,false).0')
