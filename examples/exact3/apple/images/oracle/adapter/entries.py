from .session import section
import re

def body(text,name,stub):
    """Keep the exported Rust signature and replace everything inside it."""
    marker='fn '+name+'('
    assert text.count(marker)==1,name
    start=text.index('{',text.index(marker))
    end=start+1
    depth=1
    while depth:
        depth+=(text[end]=='{')-(text[end]=='}')
        end+=1
    return text[:start+1]+'\n'+stub+'\n'+text[end-1:]

def calls(site,lib,out):
    path=site/'src/entries.rs'
    text=path.read_text()
    # Assign each exported constructor a stable input tag. Its previous
    # factory and carrier selector are discarded from the invocation.
    text=body(text,'$name','entry_host::construct($factory,(bytes,len),id,Viewport{width,height,font},measure.into(),links)')
    text=text.replace('$factory:ident','$factory:expr')
    for i,suffix in enumerate(['','_dialogs','_back_guards']):
        for j,prefix in enumerate(['create','create_inputs','create_styled','create_styled_inputs']):
            symbol='"'+prefix+suffix+'"'
            text,n=re.subn('('+symbol+r', )(?:un)?styled_engine, (Option<Measure>|StyledMeasure)(?:, captured::\w+)?\);',
                           lambda m:m[1]+str(i*4+j)+', '+m[2]+');',text)
            assert n==1,symbol
    for tag,suffix in enumerate(['','_accessible','_paired','_accessible_paired']):
        text=body(text,'exact_images_take'+suffix,'entry_host::take(raw,'+str(tag)+')')
    text=body(text,'exact_images_press','input::input(raw,1,*t,*shown,0,0,ptr::null(),0,&mut *queued)')
    text=body(text,'exact_images_text','input::input(raw,2,*t,*shown,0,0,bytes,len,&mut *queued)')
    text=body(text,'exact_images_native','input::input(raw,3,*target,*shown,kind,request,value,len,&mut *queued)')
    text=body(text,'exact_images_acknowledge','entry_host::finish(raw,*ack,1)')
    text=body(text,'exact_images_refuse','entry_host::finish(raw,*ack,2)')
    text=body(text,'set_presented_dialogs','''let s=&mut *raw.cast::<ImageSession>();
            let engine=s.base.engine();
            let open=match k::aim_presented(engine.is_ok(),count as u64).unwrap(){
                1=>&[][..],
                2=>slice::from_raw_parts(nodes,count),
                _=>panic!("report the dialog stack to a live image session"),
            };
            s.images.set_presented_dialogs(&mut engine.unwrap().engine,open);''')
    text=body(text,'acknowledge_dialogs','entry_host::dialogs(raw,*ack,context,receive)')
    text=body(text,'exact_images_clock_shown_submit',
              'entry_host::field(raw,1,*target,*shown,ptr::null(),0,false,&mut *queued)')
    text=body(text,'exact_images_clock_shown_text_with_capture',
              'entry_host::field(raw,2,*target,*shown,bytes,len,secure_at_capture,&mut *queued)')
    text=text.replace('if !raw.is_null()', 'if k::aim_release(!raw.is_null()).unwrap()')
    text=text.replace('Ok(Verdict::WrongSession | Verdict::StaleGeneration | Verdict::Dropped) => true',
                      'Ok(v) if k::aim_ignore(v as u32).unwrap()=>true')
    text=section(text,'            if s.shown != Some(shown)', '            let event = Event::Native', '''            let same=admission::same(s.pending.shown(),shown);
            if entry_host::flush(s,DISPATCH,true,same,&mut false)?==4 {
                return Ok(Verdict::Dropped);
            }
''')
    text=text.replace('match s.drain::<0>(DISPATCH, &mut *ran) {','match entry_host::flush(s,DISPATCH,false,false,&mut *ran) {')
    text=text.replace('Ok(()) => captured::run_wake','Ok(_) => captured::run_wake')
    path.write_text(text)
    lib=lib.replace('if !raw.is_null() {\n        s.shown', 'if k::aim_capture(!raw.is_null(),s.shown.is_some()).unwrap()==2 {\n        s.shown')
    lib=messages(lib)
    lib+='''
fn message(kind:u32,v:Verdict)->String {
    let mut bytes=[0;160];
    let len=k::aim_message(&mut bytes,kind,v as u32).unwrap() as usize;
    assert_ne!(len,0);
    String::from_utf8(bytes[..len].to_vec()).unwrap()
}
'''
    # Only the scratch runtime copies receive bindings. The byte comparison
    # against the stock build output has already completed.
    path=out/'snapshot.rs'
    snap=path.read_text()
    snap=section(snap,'        let (row_y, row_height) = if row.role','        let out = ExactReorderRow','''        let item=scene.item(row.row_node);
        let pos=crate::k::aim_reorder(row.role,row.first_y.to_bits(),item.is_some(),
            item.map_or(0,|i|i.node.y.to_bits()),item.map_or(0,|i|i.node.height.to_bits())).unwrap();
        let (row_y,row_height)=(f32::from_bits(pos as u32),f32::from_bits((pos>>32) as u32));
''')
    path.write_text(snap)
    # Same catalogue contract as the Apple lead's revision consumer.
    # Keep the image export names emitted by the stock build script.
    path=out/'revision.rs'
    rev=body(path.read_text(),'exact_revision_header','''
        match crate::k::apple_revision_header(!revision.is_null()).unwrap() {
            1 => &(*revision.cast::<Revision>()).header,
            _ => ptr::null(),
        }
    ''')
    rev=body(rev,'exact_revision_rows','''
        const TABLES: usize = Array::Replaces as usize + 1;
        let frame = &*revision.cast::<Revision>();
        let catalogue: [[u64; 2]; TABLES] = core::array::from_fn(|i| {
            Array::of(i as u32).map(|kind| {
                let (p, n) = frame.array(kind);
                [p.expose_provenance() as u64, n as u64]
            }).unwrap_or_default()
        });
        let request = crate::k::apple_revision_rows(array, Array::Replaces as u32).unwrap();
        let mut loan = [0; 2];
        crate::k::apple_revision_loan(request, catalogue.as_flattened(), &mut loan).unwrap();
        *count = loan[1] as usize;
        ptr::with_exposed_provenance(loan[0] as usize)
    ''')
    path.write_text(rev.replace('if !revision.is_null()', 'if crate::k::apple_revision_release(!revision.is_null()).unwrap()==2'))
    return lib

def messages(text):
    names=['post','turn','image size','scroll','image acknowledgement','image refusal','dialog acknowledgement','post shown']
    for i,name in enumerate(names,1):
        text=re.sub(r'format!\(\s*"'+name+r' \{(v|verdict):\?\};[^"]*"\s*\)',rf'message({i},\1)',text)
    for i,name in enumerate(['image size records','image size source','invalid image scroll','native queue requires'],9):
        text=re.sub('"'+name+r'[^"]*"\s*\.(?:into|to_string)\(\)',f'message({i},Verdict::Idle)',text)
    return text
