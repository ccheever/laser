from pathlib import Path

def patch(s):
    def splice(start, end, value, after=''):
        nonlocal s
        a=s.index(start,s.index(after))
        b=s.index(end,a)
        s=s[:a]+value+'\n'+s[b:]
    s=s.replace('use std::collections::{BTreeMap, BTreeSet};','use std::collections::BTreeSet;')
    splice('    format!("pageView','\n}', '    string(|b|web_derives_view(flat.resource as u32,flat.field as u32,b))')
    s=s.replace('format!("pageView(resources[{id}],-1)")','string(|b|web_derives_view(id,u32::MAX,b))')
    splice('    if plan.resource_pages.is_empty()', '    Some(loaded_view', '''    let length=ops.get(1)?;
    if !web_derives_length(!plan.resource_pages.is_empty(),callback_end==Some(length.pc),
        length.op as u32,length.args[0] as u32).unwrap(){return None}''','fn length_input(')
    splice('    if plan.pagination(', '\n}', '    resource_field(plan,Opcode::LoadResource,id)','fn resource_input(')
    splice('    let conditional =','    // Keep instruction', '    let conditional=web_derives_checks(5,0,&raw(plan,code)).unwrap()==1;')
    splice('                Opcode::PendingResource =>', '                op => match', '''                Opcode::PendingResource|Opcode::FailedResource|Opcode::FailureResource
                | Opcode::PendingMutation|Opcode::FailedMutation|Opcode::FailureMutation=>resource_field(plan,i.op,id),''')
    splice('fn check_read(', 'pub(crate) fn dependencies',Path('oracle/adapter/derive.rs').read_text())
    splice('    plan.router.is_none()', '\n}', '''    let flags=[plan.router.is_some(),plan.facts.route_arms.is_some(),plan.facts.cold_region.is_some(),
        !plan.resources.is_empty(),!plan.mutations.is_empty(),!plan.timers.is_empty()];
    web_derives_standalone(flags.into_iter().enumerate().fold(0,|v,(i,b)|v|((b as u32)<<i))).unwrap()''','fn standalone(')
    splice('                    && (crate::active::depends', '            })', '''                    && web_derives_transaction(crate::active::depends(plan,d.body),
                        range_may_refuse(plan,d.body,std::iter::empty()),crate::active::numeric(plan,d.ty),
                        crate::resource::guarded(plan,Some(d.body)),string_checks(plan,d.body),
                        range_may_refuse(plan,d.body,action_bodies(plan)),crate::lowering::lower(plan,d.body).is_err()).unwrap()''')
    splice('    let ops = crate::active::walk', '    let read_slots', '    if check(plan,d.body,4,0){return false}','fn validator_disjoint_on_route(')
    splice('    crate::active::walk(', '\n}', '    check(plan,body,1,0)','pub(crate) fn string_checks')
    splice('    string_checks(', '\n}', '    check(plan,body,2,8*crate::resource::guarded(plan,Some(body)) as u32)','pub(crate) fn validation_candidate')
    splice('fn range_may_refuse(', '#[cfg(test)]','','pub(crate) fn scalar_may_refuse')
    import runpy
    return runpy.run_path("oracle/adapter/input.py")["patch"](s)
