"""Use the resource owner's declarations at their original call sites."""
from pathlib import Path
import os,re

def providers():
    # The isolated mutation directory has no peer groups. Use the same
    # immutable provider snapshot staged before entering kmutate.
    path=Path(os.environ['TMPDIR'])/'providers.lsrk'
    if os.environ.get('KMUTATE_ROOT'):
        return path.read_text()
    selected=[]
    for file, names in [
        ('sanitize/sanitize',('WEB_SANITIZE_PART','web_sanitize_append','web_sanitize_cut',
            'web_escape_inline_script_part','web_escape_inline_script')),
        ('resources/script',('web_resource_quote',)),
        ('resources/view',('web_resource_probe','web_resource_turn_query','web_resource_slot_source')),
    ]:
        src=(Path('..')/(file+'.lsrk')).read_text()
        for name in names:
            m=re.search(r'^(?:@export_abi\n)?(?:pub )?(?:fn '+name+r'\(|const '+name+r':).*(?:\n\t.*)*',src,re.M)
            assert m, name
            selected.append(m[0])
    return '\n'.join(selected)+'\n'

def joined(code):
    return code.replace('from "script.lsrk" import web_resource_quote','')+'\n'+providers()

def bridge():
    # Reuse the peer's lazy query driver without changing resource.rs.
    live=Path('../resources/oracle/adapter/live.rs').read_text()
    # The peer installs its own K slot closure as crate::resource_closure.
    # That closure belongs to the resource and active owners, so this
    # bridge keeps the pinned sibling functions the probe answered before.
    for peer,stock in [('crate::resource_closure::writable','crate::active::writable'),
                       ('crate::resource_closure::changing','active::changing_regions'),
                       ('crate::resource_closure::reached','active::reached')]:
        live=live.replace(peer,stock)
    assert 'resource_closure' not in live
    return '''
use crate::{active,projection::props,resource::sources};
use super::extended_events;
use k::{web_resource_probe,web_resource_slot_source,web_resource_turn_query};

// The peer's probe loop reports to its own test tracer. This harness
// observes web_resource_probe at the ABI return site instead.
fn observe_call() {}

fn transactional(plan:&Plan)->bool {
    *plan.facts.transactional.get_or_init(|| transactional_fact(plan))
}
''' + live[:live.index('fn live_fact')] + live[live.index('fn transactional_fact'):live.index('pub(crate) fn has_live_style')] + live[live.index('pub(crate) fn slots'):]
