from observe import base, src, crate, replace
from pathlib import Path
import shutil

def body(module, signature, content):
    path=src/(module+'.rs')
    text=path.read_text()
    start=text.index('{',text.index(signature))
    indent=text[text.rfind('\n',0,text.index(signature))+1:text.index(signature)]
    indent=indent[:len(indent)-len(indent.lstrip())]
    end=text.index('\n'+indent+'}',start)
    path.write_text(text[:start+1]+'\n'+content+text[end:])

def install():
    base()
    shutil.copyfile('oracle/wire.rs',src/'wire.rs')
    shutil.copyfile('oracle/adapter/catalog.rs',src/'catalog.rs')
    shutil.copyfile('oracle/adapter/build.rs',crate/'build.rs')
    replace('lib','mod catalog;','extern crate eo_k as k;\nmod wire;\nmod catalog;')
    replace('lib','pub const fn field_number','pub fn field_number')
    body('lib','pub fn field_number','    k::eo_field_number(place).unwrap()')
    body('lib','fn set_places(',Path('oracle/adapter/sets.rs').read_text())
    a=(src/'lib.rs').read_text()
    replace('lib',a[a.index('                let reply_landed'):a.index('                let due =\n                    hook.state')],'''                let flags=k::eo_turn(matches!(turn.cause,Cause::Deliver(_)),
                    turn.verdict==Verdict::Accepted,turn.verdict==Verdict::ReplyRefused,
                    !turn.writes.is_empty()).unwrap();
                let (accepted,wrote)=(flags&1!=0,flags&2!=0);
''')
    replace('links','impl CollectionLinks {','impl CollectionLinks {\n'+Path('oracle/adapter/links.rs').read_text())
    body('links','pub fn for_admitted_plan(', '        Self::from_mask(k::eo_for_admitted_plan(wire::facts(opened)).unwrap())')
    body('links','pub fn for_plan(declaration:', '''        let d=declaration;
        let flags=[d.has_mapped_fields(),d.has_composite_key(),d.is_in_served_order(),d.has_projected_order()];
        Self::from_mask(k::eo_for_plan(flags.iter().enumerate().map(|(i,b)|u32::from(*b)<<i).sum()).unwrap())''')
    body('links','pub(super) fn check(','''        if k::eo_select(wire::facts(plan),self.mask()).unwrap() { Ok(()) }
        else { Err(format!("collection {:?}: regenerate its product links from the admitted plan",plan.declaration().name)) }''')
    replace('paged','        if number >= max {','        if k::eo_next(number,max,true,false).unwrap()==1 {')
    replace('paged','        if repeated {','        if k::eo_next(number,max,true,repeated).unwrap()==2 {')
    import sys
    sys.path.insert(0,str(Path('oracle/adapter').resolve()))
    import state
    state.door()
    state.source(body)
    state.page()
    state.callbacks(body)
