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
    # A supplemental process can rename just the loan. The Rust plan stays
    # unchanged, so returning its own digest instead of K's is observable.
    replace('wire','    Ok(buf)','''    if std::env::var_os("EO_RENAME_LOAN").is_some() {
        assert_eq!(&buf[32..37],b"items");
        buf[32]=b'X';
    }
    Ok(buf)''')
    shutil.copyfile('oracle/adapter/catalog.rs',src/'catalog.rs')
    shutil.copyfile('oracle/adapter/build.rs',crate/'build.rs')
    replace('lib','mod catalog;','extern crate eo_k as k;\nmod wire;\nmod catalog;')
    replace('lib','pub const fn field_number','pub fn field_number')
    with (src/'lib.rs').open('a') as out: out.write('\n'+Path('oracle/adapter/overflow.rs').read_text())
    body('lib','pub fn field_number','''    let number=k::eo_field_number(place).unwrap();
    if number==0 {signal_overflow()}
    number''')
    body('lib','fn row_fields(',Path('oracle/adapter/fields.rs').read_text())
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
    replace('links','use records::origin::EditLink;', 'use records::origin::EditLink;\nuse crate::paged::PagingLinks as PageLinks;')
    replace('links','pub(super) read_plan: ReadPlan,','tags:u32,\n}\n\npub(super) struct Bound {')
    state.span('links','    pub const FLAT: Self =', '    /// Resolve the links', '''    pub const FLAT: Self = Self { tags:0 };
    pub const NOTEBOOK: Self = Self { tags:40 };

''')
    # Only static Rust dependency signatures live in Bound. The selection
    # is a K word even for products built one feature at a time.
    for module in ('lib','served','paged'):
        path=src/(module+'.rs')
        text=path.read_text()
        for field in ('paging','ranked','projected','window','decode_mapped'):
            text=text.replace('links.'+field,'links.bindings().'+field)
        path.write_text(text)
    for field in ('projected','decode_mapped'):
        path=src/'links.rs'
        text=path.read_text().replace('self.'+field,'self.bindings().'+field)
        path.write_text(text)
    for fn in ('capture_fn','has_mapped_decoder','has_projected_order'):
        replace('links','const fn '+fn+'(', 'fn '+fn+'(')
    for op,name in enumerate(('mapped_fields','paging','composite_window','served_order','projected_order'),1):
        sig=f'pub const fn with_{name}(mut self)'
        body('links',sig,f'        Self::from_mask(k::eo_with(self.tags,{op}).unwrap())')
        replace('links',sig,f'pub fn with_{name}(self)')
    body('links','pub fn decode(','''        match k::eo_reader(self.tags).unwrap() {
            0=>CollectionPlan::decode_flat(envelope,admission),
            1=>CollectionPlan::decode_served_extended(envelope,admission),
            2=>CollectionPlan::decode(envelope,admission),
            3=>(self.bindings().paging.unwrap().read)(envelope,admission).map(|(plan,_)|plan),
            _=>unreachable!(),
        }''')
    body('links','pub fn development_plan(','''    match k::eo_envelope(&bytes[..bytes.len().min(12)]).unwrap() {
        0=>CollectionPlan::decode_extended(bytes,admission),
        1=>CollectionPlan::decode_paged(bytes,admission).map(|(plan,_)|plan),
        2=>CollectionPlan::decode_account(bytes,admission,CollectionPlan::decode_extended).map(|(plan,_)|plan),
        _=>unreachable!(),
    }''')
    body('links','pub const fn bits(', '        k::eo_bits(self.wall,self.elapsed,self.wake).unwrap() as u8')
    body('links','pub const fn from_bits(','''        let tags=k::eo_unbits(bits as u32).unwrap();
        Self {wall:tags&1!=0,elapsed:tags&2!=0,wake:tags&4!=0}''')
    for name in ('bits','from_bits'):
        replace('links','pub const fn '+name+'(', 'pub fn '+name+'(')
    state.rows(body)
    state.session(body)
    body('links','pub fn reads_wall_clock(','''    let p=opened.plan();
    let mut names=Vec::new();
    for r in &p.resources {
        let name=p.str(r.source).as_bytes();
        names.extend(u32::try_from(name.len()).expect("resource name length").to_le_bytes());
        names.extend(name);
    }
    match k::eo_resources(&names).unwrap(){0=>false,1=>true,_=>unreachable!()}''')
    body('links','pub fn reads_elapsed_clock(','''    k::eo_elapsed(&wire::instructions(opened)).unwrap()''')
    body('links','pub fn for_plan(opened:', '''        let wake=!exact_core_engine::never_wakes(opened.plan());
        Self::from_bits(k::eo_clocks(reads_wall_clock(opened),reads_elapsed_clock(opened),wake).unwrap() as u8)''')
    replace('served','if rows.kind != TypeKind::List || rows.elem != Some(declaration.shape) {',
            'if !k::eo_bound(rows.kind==TypeKind::List,rows.elem.is_some(),rows.elem.map_or(0,|v|v.0),declaration.shape.0).unwrap() {')
    replace('served','name.eq_ignore_ascii_case("Authorization")','k::eo_prohibited(name.as_bytes()).unwrap()')
    replace('lib','if engine.session() != session {','if !k::eo_matches(session,engine.session()).unwrap() {')
    shutil.copyfile('oracle/adapter/styled.rs',src/'styled.rs')
    import drive
    drive.install(body)
