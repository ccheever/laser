"""Compare both publishers using the reference's selection and transfer order."""
from pathlib import Path
import re

def source(src):
    raw=(src/'tx_lazy.rs').read_text()
    def item(name):
        return re.search(r'(?ms)^(?:pub\(crate\) )?(?:fn|struct) '+name+r'\b.*?^}$',raw)[0]
    digest=re.search(r'(?ms)^pub\(crate\) fn plan_digest12\b.*?^}$',(src/'web_keep.rs').read_text())[0]
    return '\n'.join(['''struct Build;
mod web_keep{
    use super::lazy::{Plan,Census};
    use sha2::{Digest,Sha256};
    pub fn eligible_indices(plan:&Plan,_:&Census)->Vec<usize>{
        if plan.encoded.is_empty(){vec![]}else{vec![0]}
    }
''',digest,''' }
mod lazy {
    use super::{find_nav_init_span,find_main_iife_span,NavSpan,BuiltWrap,build_wrap_payload,apply_external_wrap};
    impl Plan{pub fn encode(&self)->Vec<u8>{self.encoded.clone()}}
''',Path("oracle/lazy_compare.rs").read_text(),
        *re.findall(r'(?m)^const (?:MIN_LAZY_SCRIPT_BYTES|SHARED_EXTERNAL_MIN_BYTES|SHARED_EXTERNAL_MIN_DOCS):.*$',raw),
        *map(item,('Candidate','maybe_wrap_documents','analyze_document','wrap_document')),'}'])

def timers(src):
    def item(module,name):
        return re.search(r'(?ms)^(?:pub\(crate\) )?fn '+name+r'\b.*?^}$',(src/(module+'.rs')).read_text())[0]
    return '\n'.join(['mod timer_cases {',Path('oracle/timer_compare.rs').read_text(),
        item('tx_lazy','all_timers_cold_off'),'}',
        'mod active { use crate::timer_cases::Plan; use crate::pinned_plan as exact_plan; use std::collections::BTreeSet;',
        item('active','visit'),item('active','walk'),
        'fn resource_inputs(_: &Plan, list:&[exact_plan::Code])->Vec<exact_plan::Code>{list.to_vec()} }'])
