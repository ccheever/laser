def launch():
    return """let mut text=[0u8;192];
    let mut size=[0.;2];
    let mut config=[0u64;2];
    let n=exact_game_starter_3d::k::ct_launch(&mut text,&mut size,&mut config).unwrap();
    let mut fields=std::str::from_utf8(&text[..n as usize]).unwrap().split('\\0');
    let title=fields.next().unwrap();
    """
def bindings(s):
    first=s.index("for (action, key)")
    last=s.index("] {",first)+3
    return s[:first]+launch()+"""while let Some(action)=fields.next(){
        let key=fields.next().unwrap();""" +s[last:]
def options(s):
    s=re.sub(r'title: "[^"]+",','title: std::sync::OnceLock::get_or_init(&TITLE,||title.to_owned()),',s)
    s=re.sub(r'size: \[.*?\],','size,',s)
    return s+'\nstatic TITLE: std::sync::OnceLock<String>=std::sync::OnceLock::new();\n'
lib.write_text(bindings(lib.read_text()).replace("exact_game_starter_3d::k::","crate::k::"))
main=lib.parent/'main.rs'
s=main.read_text().replace('    let start =',launch()+'    let start =').replace('.seed(SEED)','.seed(config[0])')
main.write_text(options(s))
schema=crate/'examples/schema.rs'
schema.write_text(schema.read_text().replace('    exact_game_web::',launch()+'    exact_game_web::').replace('::<TheGame>(SEED)','::<TheGame>(config[0])'))
