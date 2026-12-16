import shutil


def metadata(src, replace):
    shutil.copyfile('oracle/adapter/meta.rs', src/'meta.rs')
    p=src/'lib.rs'
    replace(p,'        let clean: String = slug','\n    }','        crate::adapter::defaults(slug)')
    (src/'defaults.rs').write_text(open('oracle/adapter/defaults.rs').read().replace('exact_macos::WindowConfig','crate::WindowConfig'))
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
    replace(p,'fn compiler_work_dir(', 'fn swift_job_flags(',open('oracle/adapter/work.rs').read())
    replace(p,'    let mut flags = if release {','\n}', '    crate::adapter::swift_job(work,release,help)')
    prebuilt(src/'prebuilt.rs',replace)
    p=src/'package.rs'
    p.write_text(p.read_text().replace('reply.id.trim().is_empty() || reply.status != "Accepted"',
                    '!crate::adapter::k::mac_accepted(reply.id.as_bytes(),reply.status.as_bytes()).unwrap()'))
    replace(p,'        return Err(format!(\n            "notarization status', '\n    }',
            '        return Err(package_error(1,"",&reply.status,&reply.id,0));')
    replace(p,'fn checked(cmd:', 'pub(super) fn verify(', '''fn package_error(tag:u32, label:&str, status:&str, detail:&str, seconds:u64)->String {
    crate::adapter::render(|dst|crate::adapter::k::mac_package_error(tag,label.as_bytes(),
        status.as_bytes(),detail.as_bytes(),seconds,dst))
}

fn checked(cmd:&mut Command,op:&str)->Result<Output,String>{
    let output=cmd.stdin(Stdio::null()).output().map_err(|e|package_error(3,op,"",&e.to_string(),0))?;
    if !output.status.success(){
        return Err(package_error(2,op,&output.status.to_string(),&String::from_utf8_lossy(&output.stderr),0));
    }
    Ok(output)
}

''')
    replace(p,'        match child.try_wait() {','\n    }\n}', '''        let result=child.try_wait();
        let reply=match &result {Ok(None)=>0,Ok(Some(s))=>if s.success(){1}else{2},Err(_)=>3};
        let ns=|d:Duration| u64::try_from(d.as_nanos()).unwrap_or(u64::MAX);
        match crate::adapter::k::mac_disk_job(reply,ns(start.elapsed()),ns(timeout)).unwrap() {
            1=>return Ok(()),
            2=>{
                let status=result.unwrap().unwrap();
                let detail=fs::read_to_string(log).unwrap_or_default();
                return Err(package_error(2,"hdiutil failed",&status.to_string(),&detail,0));
            }
            3=>std::thread::sleep(Duration::from_millis(100)),
            action=>{
                let _=child.kill();
                let _=child.wait();
                return Err(if action==5 {package_error(3,"wait for hdiutil","",&result.unwrap_err().to_string(),0)}
                    else {package_error(4,"","","",timeout.as_secs())});
            }
        }''')
    replace(p,'    let is_app = item.extension()', '\n}',open('oracle/adapter/ticket.rs').read())
    replace(p,'    if product.signed || product.hardened_runtime', '    Ok(MacosPackage {',open('oracle/adapter/image.rs').read())
    p=src/'publish.rs'
    publication(p,replace)
    p=src/'admit.rs'
    p.write_text(p.read_text().replace('pub use exact_apple_tool::admit::format_refusal_guidance;',
                    'pub use crate::adapter::format_refusal_guidance;'))
    p=src/'reader.rs'
    p.write_text(p.read_text().split('pub(crate) fn selected(')[0]+open('oracle/adapter/documents.rs').read())
    p=src/'resources.rs'
    replace(p,'    if name.is_empty()', '    {\n        return Err("use a relative path',
            '    if !crate::adapter::k::mac_component(name.as_bytes()).unwrap()\n')
    replace(p,'    const PRIVATE:', '    {\n        return Err(',
            '    if crate::adapter::k::mac_private(key.as_bytes()).unwrap()\n')
    p.write_text(p.read_text().replace('let mut destinations = BTreeMap::new();','let mut destinations = Vec::new();'))
    replace(p,'fn reserve(to:', 'impl Resources {',open('oracle/adapter/reserve.rs').read())
    p=src/'calls.rs'
    replace(p,'    if origin && exact_apple_tool', '        if dir.join("app.json").is_file()',
            '''    let mut sources=exact_core_plan::app_sources(plan);
    let (job,missing)=crate::adapter::providers(origin,origin && exact_apple_tool::build::native_views::local::has_calls(plan),
        has_ts,config.store && dir.join("store.rs").is_file(),config,&mut sources)?;
    if job==0 {return Ok(None);}
    if job==2 {
''')
    replace(p,'        return Err(format!(\n            "Missing app.ts for', '\n    }','        return Err(missing);')
    replace(p,'            let manifest: serde_json::Value =','                return Err(format!("The Mac host',
        """            let mut tape=vec![0;manifest.len()];
            let mut bytes=vec![0;manifest.len()];
            let n=crate::adapter::k::mac_rust_package(&manifest,&mut tape,&mut bytes).unwrap();
            if n== -2 {
                return Err(serde_json::from_slice::<serde_json::Value>(&manifest).err().map_or_else(
                    ||"K rejected valid JSON".into(),|e|e.to_string()));
            }
            assert_ne!(n,-3);
            if n>=0 {
                let package=std::str::from_utf8(&bytes[..n as usize]).unwrap();
""")
    p=src/'build.rs'
    replace(p, '    let val: serde_json::Value = serde_json::from_str(&text)', '\n}',
            '''    crate::adapter::index(&text).map(|slots|slots[20]!=0)
        .map_err(|e|format!("parse {}: {e}",manifest_path.display()))''')
    p=src/'lib.rs'
    replace(p,'fn launches_documents(', 'fn default_worker_engine()', '')
    replace(p,'        let value: serde_json::Value =','\n    }','        crate::adapter::parse(text,fallback_slug)')
    (src/'options.rs').write_text(open('oracle/adapter/options.rs').read().replace('use exact_macos::WorkspaceConfig;', 'use crate::WorkspaceConfig;'))
    p=src/'build.rs'
    replace(p,'    let mut hash = Sha256::new();','\n}',open('oracle/adapter/cache.rs').read())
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
    p=src/'workspace.rs'
    replace(p,'            let property = |prop:', '            if let Some(id) = property',
        '''            let bindings=node.bindings.iter().map(|i|plan.binding(i)).collect::<Vec<_>>();
            let ids=bindings.iter().map(|b|if b.kind==BindingKind::Prop{u32::from(b.id)}else{u32::MAX}).collect::<Vec<_>>();
            let property=|prop:PropId|{
                let offset=crate::adapter::k::mac_workspace_prop(&ids,prop as u32).unwrap();
                offset.checked_sub(1).and_then(|i|literal_string(plan,bindings[i as usize].expr))
            };
''')

    p=src/'admit.rs'
    link=p.read_text().split('    if check_links && !is_origin {',1)[1].split('\n    }\n    if refusals.is_empty()',1)[0]
    replace(p,'    let validation = MacosAppConfig::load(app_dir)', '\n}',
            open('oracle/adapter/admission.rs').read().replace('LINK_BODY',link))
    replace(p,'    if !exact_core_plan::clipboard_writer_required(plan)', '        Err("copyText requires',
        """    let action=crate::adapter::k::mac_clipboard(crate::adapter::core_plan::clipboard_writer_required(plan),is_origin).unwrap();
    if action==0{return Ok(())}
    let result=if action==1 {
""")

    p=src/'select.rs'
    replace(p,'fn plan_uses_form_controls(', '/// Select the single staticlib',
            open('oracle/adapter/features.rs').read())
    replace(p,'    let piece = match captured', '    let development = !release;', '''    let names=crate::adapter::render(|out|crate::adapter::k::mac_archive_names(
        captured.is_some(), captured.is_some_and(|c| c.clock),scroll,hover,pointer,field_keys,dialog_commands,
        transport,vectors,scene_admission,native_hints,typography,images,out));
    let (piece,catalogue)=names.split_once(char::from(0)).unwrap();
    let catalogue=catalogue.to_owned();
''')
    replace(p,'    let no_std = archive_plan.uses_no_std();','    // Every selected entry', '''    let a=&archive_plan;
    let no_std=crate::adapter::k::mac_no_std(&[a.development,a.host_requires_std,a.images,a.worlds,
        a.tier2,a.gestures,a.ibex_carrier,a.app_modules,a.clipboard_writer,a.mac_store.is_some()].map(u8::from),
        a.catalogue.as_bytes(),a.piece.as_bytes()).unwrap();
''')
    data=p.read_text()
    for before,after in [
        ('    let vectors = selection::native', '    let (columns, flags) = node_features(plan);\n    let vectors = selection::native'),
        ('plan_uses_window_links(plan)', 'flags & 4 != 0'),
        ('plan_uses_form_controls(plan)', 'flags & 16 != 0'),
        ('uses_shared_editor(plan)', 'flags & 8 != 0'),
        ('plan_uses_segments(plan, "tablist", "tab", PropId::AccessibilitySelected)', 'flags & 1 != 0'),
        ('plan_uses_segments(plan, "radiogroup", "radio", PropId::AccessibilityChecked)', 'flags & 2 != 0'),
        ('plan_uses_menu_placement(plan, "dock")', 'flags & 32 != 0'),
        ('plan_uses_menu_placement(plan, "status")', 'flags & 64 != 0'),
        ('plan_uses_prop(plan, ', 'plan_uses_prop(&columns, '),
    ]:
        assert before in data,before
        data=data.replace(before,after)
    p.write_text(data)

def publication(p,replace):
    replace(p,'pub(super) fn directory_bytes(', '#[cfg(target_os = "macos")]',
            open('oracle/adapter/tree.rs').read()+'\n')
    replace(p,'    let mut paths: Vec<(PathBuf, PathBuf, bool)>', '\n}',
            open('oracle/adapter/preflight.rs').read()+open('oracle/adapter/publication.rs').read())


def prebuilt(p,replace):
    replace(p,'    let mut input = fs::File::open(file)', '\n}', open('oracle/adapter/digest.rs').read())
    p.write_text(p.read_text().replace('format!("{:x}", Sha256::digest(inputs))','crate::adapter::sha(&inputs)'))
    shutil.copyfile('oracle/adapter/recipe.rs',p.parent/'recipe.rs')
    replace(p,'    let inputs = serde_json::to_vec(&(', '    Ok(Record {',
            '    let inputs=crate::adapter::recipe_bytes(&args,plan.deployment_target.as_deref(),links,store.as_deref(),&plan.mac_store_sources);\n')
    replace(p,'pub(super) fn export(', '#[cfg(test)]',
            open('oracle/adapter/pack.rs').read()+'\n')
