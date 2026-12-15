import shutil


def metadata(src, replace):
    shutil.copyfile('oracle/adapter/meta.rs', src/'meta.rs')
    replace(src/'lib.rs','        let clean: String = slug','        Self {','')
    p=src/'lib.rs'
    p.write_text(p.read_text().replace('format!("com.exact.{clean}")','crate::adapter::bundle_id(slug)'))
    replace(p,'        for (name, value) in [','\n    }','        crate::adapter::window(self)')
    replace(p,'        if self.name.trim().is_empty()', '\n    }','        crate::adapter::config(self)')
    replace(src/'workspace.rs', '        if self.panes.len()', '\n    }',
            '        crate::adapter::workspace(self.panes.len(), self.dividers.len(), self.identifiers().cloned().collect())')
    p=src/'plist.rs'
    p.write_text(p.read_text().split('fn render(config:')[0]+
                 'use crate::adapter::render_plist as render;\n'
                 'pub(crate) use crate::adapter::entitlement as capture_entitlements;\n')
    p=src/'build.rs'
    replace(p,'    format!("{:x}", Sha256::digest(bytes))','\n}', '    crate::adapter::sha(bytes)')
    replace(p,'    let mut flags = if release {','\n}', '    crate::adapter::swift_job(work,release,help)')
    p=src/'prebuilt.rs'
    replace(p,'    let mut input = fs::File::open(file)', '\n}', open('oracle/adapter/digest.rs').read())
    p.write_text(p.read_text().replace('format!("{:x}", Sha256::digest(inputs))','crate::adapter::sha(&inputs)'))
    p=src/'package.rs'
    p.write_text(p.read_text().replace('reply.id.trim().is_empty() || reply.status != "Accepted"',
                    '!crate::adapter::k::mac_accepted(reply.id.as_bytes(),reply.status.as_bytes()).unwrap()'))
    replace(p,'        match child.try_wait() {','\n    }\n}', '''        let result=child.try_wait();
        let reply=match &result {Ok(None)=>0,Ok(Some(s))=>if s.success(){1}else{2},Err(_)=>3};
        let ns=|d:Duration| u64::try_from(d.as_nanos()).unwrap_or(u64::MAX);
        match crate::adapter::k::mac_disk_job(reply,ns(start.elapsed()),ns(timeout)).unwrap() {
            1=>return Ok(()),
            2=>{
                let status=result.unwrap().unwrap();
                let detail=fs::read_to_string(log).unwrap_or_default();
                return Err(format!("hdiutil failed ({status}): {}",detail.trim()));
            }
            3=>std::thread::sleep(Duration::from_millis(100)),
            action=>{
                let _=child.kill();
                let _=child.wait();
                return Err(if action==5 {format!("wait for hdiutil: {}",result.unwrap_err())}
                    else {format!("hdiutil timed out after {} seconds. Check disk image services or omit --dmg",timeout.as_secs())});
            }
        }''')
    p=src/'publish.rs'
    replace(p,'                if !entry.file_type()', '\n                {',
            '''                if !crate::adapter::k::mac_pack_entry(entry.file_type().map_err(|e|e.to_string())?.is_file(),
                    entry.file_name().as_encoded_bytes()).unwrap()''')
    replace(p,'    for (index, (from, to, existed))','\n}',open('oracle/adapter/publication.rs').read())
    p=src/'admit.rs'
    p.write_text(p.read_text().replace('pub use exact_apple_tool::admit::format_refusal_guidance;',
                    'pub use crate::adapter::format_refusal_guidance;'))
    p=src/'reader.rs'
    replace(p,'        if let Some((header, _)) = src.split_once', '        let file = root',
            '''        let path = match crate::adapter::k::mac_document(src.as_bytes()).unwrap() {
            -2 => return Err(refuse("requires a local HTML file inside the app directory")),
            -1 => continue,
            start => &src[start as usize..],
        };
''')
    p=src/'resources.rs'
    replace(p,'    if name.is_empty()', '    {\n        return Err("use a relative path',
            '    if !crate::adapter::k::mac_component(name.as_bytes()).unwrap()\n')
    replace(p,'    const PRIVATE:', '    {\n        return Err(',
            '    if crate::adapter::k::mac_private(key.as_bytes()).unwrap()\n')
    replace(p,'    const RESERVED:', ' {\n        return Err("choose a name outside',
            '    if crate::adapter::k::mac_reserved(root.as_bytes()).unwrap()')
    p=src/'calls.rs'
    replace(p,'    if origin && exact_apple_tool', '        if dir.join("app.json").is_file()',
            '''    let mut sources=exact_core_plan::app_sources(plan);
    let job=crate::adapter::providers(origin,origin && exact_apple_tool::build::native_views::local::has_calls(plan),
        has_ts,config.store && dir.join("store.rs").is_file(),config,&mut sources)?;
    if job==0 {return Ok(None);}
    if job==2 {
''')
    p=src/'build.rs'
    replace(p, '    let val: serde_json::Value = serde_json::from_str(&text)', '\n}',
            '''    crate::adapter::index(&text).map(|slots|slots[20]!=0)
        .map_err(|e|format!("parse {}: {e}",manifest_path.display()))''')
    p=src/'lib.rs'
    replace(p,'fn launches_documents(', 'fn default_worker_engine()', '')
    replace(p,'        let value: serde_json::Value =','        let mut config = Self::defaults_for',
            '''        let slots=crate::adapter::index(text).map_err(|e|format!("parse app.json: {e}"))?;
        let values=slots[..18].iter().map(|&at|crate::adapter::value_at(text,at)).collect::<Vec<_>>();
        let pick=|i:usize|values[i].as_ref();
''')
    import re
    text=p.read_text()
    for i,key in enumerate(['name','id','version','buildNumber']):
        pat=r'value\s*\.pointer\("/app/'+key+r'"\)\s*\.or_else\(\|\| value.get\("'+key+r'"\)\)'
        text,n=re.subn(pat,f'pick({i})',text)
        assert n==1
    text=text.replace('if let Some(macos) = value.pointer("/host/macos") {','{')
    text=text.replace('if let Some(win) = macos.get("window") {','{')
    text=text.replace('launches_documents(&value)','slots[21]!=0')
    for i,key in enumerate('protocol_handlers start_url launch minimumOS activationPolicy workerEngine store storeSources workspace width height minWidth minHeight keepRunning'.split(),4):
        text,n=re.subn(r'(value|macos|win)\s*\.get\("'+key+r'"\)',f'pick({i})',text)
        assert n==1,(key,n)
    p.write_text(text)
    p=src/'build.rs'
    p.write_text(p.read_text().replace('hash.update(crate::links::IMAGE_PIXELS);',
                                      'hash.update(crate::adapter::image_pixels());'))
    p=src/'launch.rs'
    p.write_text(p.read_text().split('pub(crate) fn sources(')[0]+open('oracle/adapter/sources.rs').read())
    p=src/'admit.rs'
    replace(p,'    let supported = |d: &Declaration|','    let parse = exact_core_link::parse_style;',
    '''    let supported = |d: &Declaration| {
        let mut tracks=Vec::<u8>::new();
        let available=match d{
            Declaration::EmptyAnim(_)=>true,
            Declaration::KeyframeAnims(list)=>{
                for entry in list.entries().iter(){
                    for s in entry.stops.iter(){
                        tracks.extend([s.translate.is_some(),s.scale.is_some(),s.rotate.is_some(),s.background.is_some()].map(u8::from));
                    }
                }
                true
            }
            _=>false
        };
        crate::adapter::k::mac_opacity(available,&tracks).unwrap()
    };
''')
    p=src/'workspace.rs'
    text=p.read_text().replace('for id in workspace.identifiers() {','for (index,id) in workspace.identifiers().enumerate() {')
    p.write_text(text)
    replace(p,'            let expected = if workspace.panes.contains(id)', '                return Err(format!("host.macos.workspace testId {id:?} requires',
    '''            let tag=match kind {
                Some(NodeType::View)=>1,Some(NodeType::Control)=>2,
                Some(NodeType::ScrollView)=>3,Some(NodeType::TextInput)=>4,_=>0
            };
            let error=crate::adapter::k::mac_workspace_kind(index as u32,workspace.panes.len() as u32,
                workspace.dividers.len() as u32,tag,ty.unwrap_or_default().as_bytes()).unwrap();
            if error!=0 {
                let description=["","pane","range input","scroll","text field"][error as usize];
''')
    for n in ['select','reader','workspace','plist']:
        p=src/(n+'.rs')
        text=p.read_text().replace('exact_apple_tool::selection::literal_string','crate::adapter::literal_string')
        text=text.replace('selection::literal_string(', 'crate::adapter::literal_string(')
        p.write_text(text)
    p=src/'meta.rs'
    p.write_text(p.read_text().replace('serde_json::to_string(w).unwrap()', 'workspace_json(w)'))
    p=src/'plist.rs'
    replace(p, 'fn xml_escape(', '/// Render a well-formed', '')
    replace(p, '    use exact_schema::PropId;', '    render(config, has_bundled_fonts, &menus)',
            '    let menus=crate::adapter::permissions(plan,purposes,callbacks)?;\n')
    p=src/'resources.rs'
    p.write_text(p.read_text().replace('crate::adapter::k::mac_component(name.as_bytes()).unwrap()',
                                       'crate::adapter::component(name)'))
    p=src/'admit.rs'
    replace(p,'    let motion = motion_refusals(plan);','\n}',
        '''    let mut refresh=pull_to_refresh_refusal(plan);
    let mut press=None;
    let mut animations=None;
    for refusal in motion_refusals(plan) {
        if refusal.key.as_deref()==Some("host.macos.press-feedback"){press=Some(refusal)}
        else{animations=Some(refusal)}
    }
    let size=|r:&Option<MacosAdmissionRefusal>|r.as_ref().map_or(0,|r|r.sites.len());
    let sequence=crate::adapter::presentation(size(&refresh),size(&press),size(&animations));
    let has_motion=sequence.iter().any(|&tag|tag>1);
    let mut refusals=Vec::new();
    for tag in sequence {
        refusals.push(match tag {1=>refresh.take(),2=>press.take(),3=>animations.take(),_=>None}.unwrap());
    }
    (refusals,has_motion)''')
    p=src/'workspace.rs'
    p.write_text(p.read_text().replace('let mut names = BTreeMap::new();','let mut nodes = Vec::new();'))
    replace(p,'                if names.insert(id, kind)', '            let tag=match kind',
        '''                nodes.push((id,kind));
            }
        }
        let ids=workspace.identifiers().collect::<Vec<_>>();
        let names=nodes.iter().map(|pair|pair.0).collect::<Vec<_>>();
        let found=crate::adapter::workspace_nodes(&ids,&names)
            .map_err(|index|format!("host.macos.workspace testId {:?} occurs more than once",ids[index]))?;
        for (index,id) in ids.into_iter().enumerate() {
            let Some(&(_, (kind,ty)))=nodes.get(found[index] as usize) else {
                return Err(format!("host.macos.workspace references missing literal testId {id:?}"));
            };
''')
    # Keep the development fallback expression in the compiled Rust module.
    # Both core-plan calls in that module resolve to vendored K queries.
    p=src/'build.rs'
    p.write_text(p.read_text()+'\nuse crate::adapter::core_plan as exact_core_plan;\n')
    for file in ['calls.rs','select.rs']:
        p=src/file
        text=p.read_text().replace('exact_core_plan::has_app_sources(', 'crate::adapter::has_app_sources(')
        text=text.replace('exact_core_plan::clipboard_writer_required(', 'crate::adapter::core_plan::clipboard_writer_required(')
        p.write_text(text.replace('exact_core_plan::app_sources(', 'crate::adapter::app_sources('))
    shutil.copyfile('oracle/adapter/queries.rs',src/'queries.rs')
    shutil.copyfile('vendor/engine/core-plan/bytecode/oracle/adapter/tables.rs',src/'tables.rs')
    replace(src/'select.rs','pub fn macos_target_triple()', 'fn plan_uses_form_controls(',
        '''pub fn macos_target_triple() -> &'static str {crate::adapter::macos_target_triple()}
pub fn swift_target_triple(minimum_os:&str)->String{crate::adapter::swift_target_triple(minimum_os)}
use crate::adapter::worker_font_weights;

''')
