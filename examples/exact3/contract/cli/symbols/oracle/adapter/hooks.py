"""Replace private bodies in a build copy or observe the unmodified answers."""
def hook(text,signature,indent,prefix,live,record):
    start=text.index(signature)
    body=text.index('{',start)+1
    end=text.index('\n'+' '*indent+'}',body)
    stock=text[body:end]
    replacement=prefix+'\n'+(live if record is None else record.replace('STOCK',stock))
    return text[:body]+'\n'+replacement+text[end:]

def patch(name,t,live):
    if name=='types':
        t=hook(t,'fn aliases(',0,'let packet=alias_packet(shapes,editor);','''
    let lines=super::project(packet,cli_k::cli_symbol_aliases);
    assert_eq!(lines.lines().count(),shapes.map.len());
    shapes.map.keys().zip(lines.lines()).filter(|(_,s)| !s.is_empty())
        .map(|(k,s)|(k.clone(),s.to_owned())).collect()''',None if live else '''
    let answer=(|| {STOCK})();
    let mut rows=String::new();
    for name in shapes.map.keys() {
        if let Some(alias)=answer.get(name) {rows.push_str(alias)}
        rows.push('\\n');
    }
    super::capture("symbol_aliases",packet,&[],&rows);
    answer''')
        t=hook(t,'fn signature(',0,'let packet=signature_packet(&names,types,result);',
               'super::project(packet,cli_k::cli_symbol_signature)',None if live else '''
    let answer=(|| {STOCK})();
    super::capture("symbol_signature",packet,&[],&answer);
    answer''')
    if name=='hints':
        t=hook(t,"fn suggestion<'a>(",4,'let packet=hint_packet(file,c,name,shadowed,timer,call);','''
        let answer=super::project(packet,cli_k::cli_symbol_hint);
        if answer.is_empty() {return None}
        c.actions.iter().map(|a|a.name.as_str()).chain(c.props.iter().chain(&c.injects).map(|a|a.name.as_str())).find(|s|*s==answer)''',None if live else '''
        let answer=(|| {STOCK})();
        super::capture("symbol_hint",packet,&[],answer.unwrap_or_default());
        answer''')
    if name=='partial':
        t=hook(t,'fn hides(',4,'let packet=hide_packet(self,span,target);',
               'super::project(packet,cli_k::cli_symbol_hides)=="1"',None if live else '''
        let answer=(|| {STOCK})();
        super::capture("symbol_hides",packet,&[],if answer {"1"} else {"0"});
        answer''')
        t=hook(t,'fn shadows(',0,'','''
    let mut all=Vec::new();
    for (source,h) in hidden {
        let bits=super::project(shadow_packet(file,*source,h),cli_k::cli_symbol_shadows);
        if bits=="-" {
            all.push(Shadow {name:h.name.clone(),component:None,site:Some(*source)});
        } else {
            assert_eq!(bits.len(),file.components.len());
            for (c,bit) in file.components.iter().zip(bits.bytes()) {
                if bit==49 {all.push(Shadow{name:h.name.clone(),component:Some(c.name.clone()),site:None})}
            }
        }
    }
    all''',None if live else '''
    let original=|hidden: &[(u32,Hidden)]| {STOCK};
    for pair in hidden {
        let selected=original(std::slice::from_ref(pair));
        let bits=if pair.1.component.is_none() {String::from("-")} else {
            file.components.iter().map(|c| if selected.iter().any(|h|h.component.as_ref()==Some(&c.name)) {'1'}else{'0'}).collect()
        };
        super::capture("symbol_shadows",shadow_packet(file,pair.0,&pair.1),&[],&bits);
    }
    original(hidden)''')
        a=t.index('        let (at, source)')
        b=t.index('                .map(|(_, kind, i)|',a)
        if live:
            t=t[:a]+'''
        let which=super::project(declaration_packet(&file,error.span),cli_k::cli_symbol_declared);
        let out=(!which.is_empty()).then(||{
            let i=which.parse::<usize>().unwrap();
            if i<file.shapes.len() {return ((),0,i)}
            let i=i-file.shapes.len();
            if i<file.fns.len() {return ((),1,i)}
            ((),2,i-file.fns.len())
        })
'''+t[b:]
        else:
            t=t[:b]+'''                
                ;
        let which=out.map(|(_,k,i)| i+if k==0 {0} else {file.shapes.len()+if k==1 {0}else{file.fns.len()}});
        super::capture("symbol_declared",declaration_packet(&file,error.span),&[],&which.map(|i|i.to_string()).unwrap_or_default());
        let out=out
'''+t[b:]
        a=t.index('    let mut read = BTreeSet::new();')
        b=t.index('        let (mut file, hidden)',a)
        selection="""
    let bits=super::project(source_packet(sources),cli_k::cli_symbol_file_by_file);
    assert_eq!(bits.len(),sources.paths().len());
    for (id, text) in sources.texts.iter().enumerate() {
        if bits.as_bytes()[id]!=49 {continue}
"""
        observation="""
    let mut seen=BTreeSet::new();
    let mask:String=sources.paths().iter().map(|p| if !seen.insert(p) || p.extension().is_some_and(|e|e=="json") {'0'}else{'1'}).collect();
    super::capture("symbol_file_by_file",source_packet(sources),&[],&mask);
"""
        t=t[:a]+(selection+t[b:] if live else observation+t[a:])
    return t
