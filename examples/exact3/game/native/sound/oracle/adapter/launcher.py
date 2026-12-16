def launch():
    return """let mut text=[0u8;192];
    let mut size=[0.;2];
    let mut config=[0u64;2];
    let n=exact_game_native_sound::k::ns_launch(&mut text,&mut size,&mut config).unwrap();
    let mut fields=std::str::from_utf8(&text[..n as usize]).unwrap().split('\\0');
    let title=fields.next().unwrap();
    """
def bindings(s):
    first=s.index("for (action, key)")
    last=s.index("] {",first)+3
    return s[:first]+launch()+"""while let Some(action)=fields.next(){
        let key=fields.next().unwrap();""" +s[last:]
def options(s):
    s=re.sub(r'title: "[^"]+",','title: {assert_eq!(title,TITLE); TITLE},',s)
    s=re.sub(r'size: \[.*?\],','size,',s)
    return s+'\nconst TITLE:&str=include_str!(concat!(env!("CARGO_MANIFEST_DIR"),"/title.txt"));\n'
p=crate/'examples/sounding.rs'
s=bindings(p.read_text()).replace('bodies: 64','bodies: config[1] as _').replace('exact_game_drift::SEED','config[0]')
p.write_text(options(s))
