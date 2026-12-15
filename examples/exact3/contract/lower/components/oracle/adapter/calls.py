"""Replace decision points, leaving the live builder and scopes in the host."""
from pathlib import Path
here=Path(__file__).resolve().parent

def install_calls(code,replace):
    def section(name):
        return (here/(name+'.rs')).read_text()
    code=code.replace('            let mut props = Vec::with_capacity(c.props.len());',
        section('declare')+'            let mut props = Vec::with_capacity(c.props.len());')
    code=replace(code,'                let id = if !matches!(pty,','                    let ty = self.ty_id(pty)?;',
        '                let id = if layout[1+pi]==1 {\n')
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
    code=code.replace('let mut body_view = if def.context.a11y_merged {',
        '''let view_job=pending.next().unwrap();
            assert_eq!(view_job[0],5);
            let mut body_view = if view_job[1]==1 {''').replace(
        '} else if crate::a11y_merge::needs_pass(&c.view) {','} else if view_job[1]==2 {')
    code=replace(code,'        let Some(def) = self.components.defs.get(&(name.to_owned(), context))',
        '            let unit = self.b.constant(&Value::Unit);',section('use'))
    code=code.replace('if !action_bindings.is_empty() || slot_arm.is_some() {','if jobs[0]&2!=0 {')
    code=code.replace('self.sites.as_mut().filter(|sites| sites.capture_uses)','self.sites.as_mut().filter(|_| jobs[0]&4!=0)')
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
