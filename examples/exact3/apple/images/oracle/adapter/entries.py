from .session import section
import re

def calls(site,lib,out):
    path=site/'src/entries.rs'
    text=path.read_text()
    text=section(text,'            let open = if links','            SelectedSession::build','''            let requested=!links.is_null() && (*links.cast::<exact_apple_session::links::Registry>()).open_at_creation;
            let open=k::aim_open(!links.is_null(),requested).unwrap();
''')
    text=text.replace('if !raw.is_null()', 'if k::aim_release(!raw.is_null()).unwrap()')
    text=text.replace('Verdict::Accepted =>','v if k::aim_ack(v as u32).unwrap()=>')
    text=text.replace('Ok(Verdict::WrongSession | Verdict::StaleGeneration | Verdict::Dropped) => true',
                      'Ok(v) if k::aim_ignore(v as u32).unwrap()=>true')
    text=text.replace('s.shown != Some(shown)','!k::aim_post(s.shown==Some(shown),true,false,false).unwrap()')
    text=text.replace('session.shown != Some(shown) || !session.accepts_shown_target(target)',
                      '!k::aim_post(session.shown==Some(shown),false,session.shown==Some(shown) && session.accepts_shown_target(target),true).unwrap()')
    text=text.replace('secure_at_capture || session.shown_field_secure(target)',
                      'k::aim_secure(true,secure_at_capture,true,session.shown_field_secure(target)).unwrap()')
    text=text.replace('Ok(Verdict::WrongSession) => {}','Ok(v) if k::aim_submit(v as u32,true).unwrap()==2 => {}')
    text=section(text,'    if !session\n        .images','    // Reserve space','''    if k::aim_submit(Verdict::WrongSession as u32,session.images.producer.snapshot().field_accepts_submit(target.node)).unwrap()==1 {
        return true;
    }
''')
    for handle in ['s','session']:
        text=text.replace(handle+'.shown==Some(shown)','admission::same('+handle+'.shown,shown)')
    path.write_text(messages(text))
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
    path=out/'revision.rs'
    path.write_text(path.read_text().replace('if !revision.is_null()', 'if crate::k::apple_revision_release(!revision.is_null()).unwrap()==2'))
    return lib

def messages(text):
    names=['post','turn','image size','scroll','image acknowledgement','image refusal','dialog acknowledgement','post shown']
    for i,name in enumerate(names,1):
        text=re.sub(r'format!\(\s*"'+name+r' \{(v|verdict):\?\};[^"]*"\s*\)',rf'message({i},\1)',text)
    for i,name in enumerate(['image size records','image size source','invalid image scroll','native queue requires'],9):
        text=re.sub('"'+name+r'[^"]*"\s*\.(?:into|to_string)\(\)',f'message({i},Verdict::Idle)',text)
    return text
