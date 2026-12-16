"""Replace design bodies in a scratch copy. Never touch a test or the pin."""
from pathlib import Path
import shutil

here=Path(__file__).resolve().parent

def install(tree,dest):
    s=(tree/'web/src/tokens.rs').read_text()
    def splice(start,end,replacement):
        nonlocal s
        a=s.index(start)
        b=s.index(end,a)
        s=s[:a]+replacement+s[b:]

    splice('// Covered rows','#[derive(Clone)]\nstruct Shape','include!("bridge.rs");\n\n')
    splice('    fn same_scripts','        let mut next = self.clone();','''    fn pair_color(&self, scheme: &str) -> Result<Option<Self>, String> {
        let paired=k::web_design_pair_color(self.sheets.len() as u32,
            self.sheets.keys().all(|f| self.paired_documents.contains(f))).unwrap();
        let action=k::web_design_prepare_token_edit(0,paired,false,true,true).unwrap();
        if action<0 { return Err(design_refused(action,"")) }
        if action==0 { return Ok(None) }
''')
    splice('        if !checked.reopen','        Ok(Self {','''        let slots=transition(4,&self.revision,&checked.base,checked.reopen,checked.shape.is_some())?;
        assert_eq!(slots,[3,1,1,0,3,0,3]);
''')
    for name,op in [('launch_copy',2),('accepted_copy',3)]:
        start=f'    pub fn {name}(&self) -> Self {{'
        splice(start,'    }\n    }\n',start+f'''
        let slots=transition({op},&self.revision,&self.revision,false,false).unwrap();
        Self {{
            fragment:self.fragment.clone(),selection:self.selection,assets:self.assets.clone(),
            ..Self::from_sources(
                self.app.clone(),
                if slots[1]==2 {{ self.launched.1.clone() }} else {{ self.source.clone() }},
                self.design_path.clone(),
                if slots[0]==2 {{ self.launched.0.clone() }} else {{ self.current.clone() }},
                if slots[2]==2 {{ self.launched_imported.clone() }} else {{ self.imported.clone() }},
            )
    ''')
    s=s.replace('if result.exit_code == 0 {','''let op=if result.exit_code==0 {0} else {7};
        if let Ok(slots)=transition(op,&self.revision,&self.revision,false,true) {
            assert_eq!(slots,[1,1,1,3,3,3,3]);''')
    splice('        if checked.reopen {','        checked.paint.apply','''        let slots=transition(5,&self.revision,&checked.base,checked.reopen,checked.shape.is_some())?;
        self.revision=Arc::new(());
        if slots[4]==3 { self.assets=checked.assets; }
        if slots[0]==3 { self.current=checked.design; }
        if slots[3]==3 { self.shape=checked.shape; }
        assert_eq!(slots[5],3);
''')
    splice('        self.advance(&checked.base)?;', '        checked.paint.apply','''        let slots=transition(6,&self.revision,&checked.base,false,checked.shape.is_some())?;
        self.revision=Arc::new(());
        if slots[4]==3 { self.assets=checked.assets; }
        if slots[1]==3 { self.source=checked.source; }
        if slots[2]==3 { self.imported=checked.imported; }
        if slots[3]==3 { self.shape=checked.shape; }
        assert_eq!(slots[5],3);
''')
    splice('    fn advance(', '    fn baseline(', '')
    splice('        (self.current, self.source)', '        self.make_current_paint_exclusive();','''        let slots=transition(1,&self.revision,&self.revision,false,false).unwrap();
        if slots[0]==2 { self.current.clone_from(&self.launched.0); }
        if slots[1]==2 { self.source.clone_from(&self.launched.1); }
        if slots[2]==2 { self.imported.clone_from(&self.launched_imported); }
        if slots[3]==2 { self.shape.clone_from(&self.launched_shape); }
        if slots[5]==2 { self.paint.clone_from(&self.launched_paint); }
''')
    s=s.replace('let same = original.same_scripts(&shape);','let same = original.scripts.matches(&shape.scripts);')
    s=s.replace('table: serde_json::json!({"styles":delta.styles,"sites":delta.shift,"inputs_sha256":hash}),',
        'table: table(&delta.styles,&delta.shift,&hash,&[],None),')
    splice('        let scheme_changed', '        Ok(SourceEdit {','''        let action=k::web_design_prepare_source(original.changes(&shape,same),original.sheet(&shape),false).unwrap();
        if action<0 { return Err(design_refused(action,"")) }
        let table=table(&candidate.styles,&candidate.sites,&hash,&[],shape.css(action).as_ref());
''')
    splice('    (color(before)', '\n}', '''    k::web_design_shift(true,true,false,false,color(before),color(next),shadow(before),shadow(next)).unwrap().then_some(())''')
    splice('        let mut table = serde_json::json!({"styles":delta', '        return Ok(TokenEdit {','''        let shape=if delta.paired_color {
            design.baseline()?.pair_color(census.edit_scheme)?.map(Arc::new)
        } else {None};
        let sheet=shape.as_ref().and_then(|s|s.css(1));
        let table=table(&delta.styles,&delta.shift,&prepared.inputs_sha256,&delta.dial_sites,sheet.as_ref());
''')
    splice('    if original.environment != edited.environment', '    let paint = if reopen','''    let changes=original.changes(&edited,original.scripts.matches(&edited.scripts));
    let action=k::web_design_prepare_token_edit(changes,original.sheet(&edited),target.is_dial(),false,false).unwrap();
    if action<0 { return Err(design_refused(action,name)) }
    let reopen=action==2;
    let sheet=edited.css(action);
    let table=table(&census.styles,&census.sites,&prepared.inputs_sha256,&[],sheet.as_ref());
    let shape=sheet.map(|_|Arc::new(edited.installed()));
''')
    splice('// The ordinary Forma writer', '#[cfg(test)]\n#[test]', '')
    s=s.replace('serde_json::json!({"routes":routes,"bytes":bytes,"stored":stored})',
                'payload::timing(4,&[routes as u64,bytes as u64,stored as u64])')
    s=s.replace('serde_json::json!({"shifts":1,"sites":0})','payload::timing(5,&[])')
    assert 'serde_json::json!' not in s
    for f in ['messages.rs','bridge.rs','table.rs','payload.rs','pages.rs']:
        shutil.copyfile(here/f,dest/'web/src'/f)
    (dest/'web/src/tokens.rs').write_text(s)
    (dest/'web/src/lib.rs').touch()
    paint=(here.parents[2]/'edits/oracle/adapter/paint_ranges.rs').read_text()
    (dest/'web/src/paint_ranges.rs').write_text('use design as web_edits;\n'+paint+'\n'+(here/'shift.rs').read_text())

def add_sources(dest):
    folder=dest/'web/src'
    p=folder/'tokens.rs'
    s=p.read_text()
    def replace(a,b):
        nonlocal s
        assert s.count(a)==1,a
        s=s.replace(a,b)
    replace('''*path != entry
                        && path.starts_with(&app)
                        && path.extension().is_some_and(|ext| ext == "contract")''',
        '''k::web_design_graph_import(*path==entry,path.starts_with(&app),
                    path.extension().is_some_and(|ext|ext=="contract")).unwrap()''')
    replace('''        if path == self.app.join("app.contract") {
            return Some(&self.source);
        }
        self.imported.get(path).map(String::as_str)''','''        let entry=self.app.join("app.contract");
        let loan=Overlay::new(&entry,&self.source,&self.imported);
        let id=k::web_design_source_at(1,1,loan.key(path),&loan.rows).unwrap();
        match id {
            0=>None,1=>Some(&self.source),_=>self.imported.get(path).map(String::as_str)
        }''')
    replace('''if std::fs::read(path).ok().as_deref() != Some(before.as_bytes()) {''','''let bytes=std::fs::read(path).ok();
            if !import_equal(true,bytes.is_some(),before.as_bytes(),bytes.as_deref().unwrap_or_default()) {''')
    replace('if expected.is_some_and(|expected| expected != text) {',
        'if !import_equal(expected.is_some(),true,expected.unwrap_or("").as_bytes(),text.as_bytes()) {')
    start=s.index('        if let Some(checked) =\n')
    end=s.index('        let checked_plan',start)
    s=s[:start]+'''        if let Some(checked)=checked {
            let entry=self.app.join("app.contract");
            let loan=Overlay::new(&entry,&self.source,&self.imported);
            let slots=loan.project(Some(&checked.path))?;
            if slots[1]!=u32::MAX {
                let row=slots.chunks_exact(2).find(|r|r[1]==u32::MAX).unwrap();
                let name=loan.names[row[0] as usize-1];
                *Arc::make_mut(&mut imported).get_mut(name).unwrap()=
                    std::mem::replace(&mut edited,self.source.clone());
            }
        }
'''+s[end:]
    s=s[:s.index('fn overlays(')]+'include!("overlay.rs");\n\n'+s[s.index('fn edit_session('):]
    replace('let (path, before) = design.selected_design().ok_or(','''let selected=design.selected_design();
    let present=k::web_design_selection(selected.is_some(),true,true).unwrap();
    let (path,before)=selected.filter(|_|present==0).ok_or(''')
    replace('if contract::design_path(&entry).as_deref() != Some(path) {',
        'if k::web_design_selection(true,contract::design_path(&entry).as_deref()==Some(path),true).unwrap()==2 {')
    replace('if params.failed {','if k::web_design_selection(true,true,!params.failed).unwrap()==3 {')
    s+='''
fn import_equal(expected:bool,available:bool,before:&[u8],observed:&[u8])->bool {
    let page=1<<26;
    (0..before.len().max(observed.len()).max(1)).step_by(page).all(|at| {
        let part=|s:&[u8]|at.min(s.len())..(at+page).min(s.len());
        k::web_design_check_imports(expected,available,&before[part(before)],&observed[part(observed)]).unwrap()
    })
}
'''
    shutil.copyfile(here/'overlay.rs',folder/'overlay.rs')
    p.write_text(s)
    # The edits group exports the corresponding K symbols in the same
    # archive. Only the generated crate's name changes at the seam.
    for source in (here.parents[2]/'edits/oracle/adapter').glob('*.rs'):
        (folder/source.name).write_text(source.read_text().replace('web_edits::','design::'))
    with (folder/'paint_ranges.rs').open('a') as f: f.write('\n'+(here/'shift.rs').read_text())
    (folder/'paint_edit/omission.rs').unlink(missing_ok=True)

def add_verdicts(dest):
    """Replace the broad adapter's remaining streaming BTreeMap."""
    folder=dest/'web/src'
    bridge=folder/'bridge.rs'
    s=bridge.read_text()
    for old,new in [
        ('        seen.clone()','        seen.decisions()'),
        ('let w = installed.replay(&row, true);',
         '''let mut w = [0; 2];
                assert_eq!(k::web_design_lookup(&installed.text, &installed.spans,
                    &row.text, &row.spans, &mut w).unwrap(), 0);'''),
        ('seen: BTreeMap<String, bool>,\n        bytes: u64,','seen: Verdicts,'),
        ('                bytes,\n',''),
        ('seen.insert(file.into(), w[7] != 0);\n                *bytes += w[4];',
         'seen.push(file, w[0] as u8, w[1]);'),
        ('seen: BTreeMap::new(),\n            bytes: 0,','seen: Verdicts::default(),'),
        ('let v: Vec<_> = seen.values().map(|b| *b as u8).collect();','let v = &seen.seen;'),
        ('Self::Compare { seen, bytes, .. } => (seen.len(), *bytes as usize, 0),',
         'Self::Compare { seen, .. } => (seen.totals[0] as usize, seen.totals[2] as usize, 0),'),
    ]:
        assert s.count(old)==1,old
        s=s.replace(old,new)
    bridge.write_text(s+'\ninclude!("verdict.rs");\n')
    shutil.copyfile(here/'verdict.rs',folder/'verdict.rs')

def add_owner(dest):
    # Switch the exact same scratch publication driver to the native
    # K owner. Leave the portable archive linked for other decisions.
    folder=dest/'web/src'
    p=folder/'bridge.rs'
    src=(here/'bridge.rs').read_text()
    start=src.index('#[derive(Clone, Default)]')
    end=src.index('fn transition(')
    p.write_text(src[:start]+'include!("storage.rs");\n\n'+src[end:])
    shutil.copyfile(here/'storage.rs',folder/'storage.rs')
    (folder/'lib.rs').touch()

def add_imports(dest):
    """Keep read_session's public input unchanged. Move the retained table."""
    folder=dest/'web/src'
    p=folder/'tokens.rs'
    s=p.read_text()
    def splice(start,end,replacement):
        nonlocal s
        a=s.index(start)
        b=s.index(end,a)
        s=s[:a]+replacement+s[b:]
    for old,new,count in [
        ('Arc<BTreeMap<PathBuf, String>>','Arc<Imports>',4),
        ('Arc<BTreeMap<_, _>>','Arc<Imports>',1),
        ('&BTreeMap<PathBuf, String>','&Imports',3),
        ('design, Arc::new(imported))','design, Arc::new(imported.into_iter().collect()))',1),
        ('include!("overlay.rs");','include!("imports.rs");',1),
    ]:
        assert s.count(old)==count,(old,s.count(old))
        s=s.replace(old,new)
    splice('        let loan=Overlay::new(', '    pub fn source_overlays', '''        self.imported.source(&entry,&self.source,path)
    }
''')
    splice('            let loan=Overlay::new(', '        let checked_plan', '''            match Arc::make_mut(&mut imported).put(Some(&entry), &checked.path, &edited) {
                -2 => (),
                -4 => return Err("The selected source is outside the published app; reopen the page".into()),
                n => { assert!(n>=0); edited.clone_from(&self.source); }
            }
        }
''')
    splice('                let expected = if path ==', '                if !import_equal', '''                let entry=self.app.join("app.contract");
                let expected=if Some(path)==self.design_path.as_deref() && path!=entry {
                    Some(self.current.as_str())
                } else {
                    imported.source(&entry,&edited,path)
                };
''')
    p.write_text(s)
    shutil.copyfile(here/'imports.rs',folder/'imports.rs')
    (folder/'lib.rs').touch()

def add_styles(dest):
    folder=dest/'web/src'
    p=folder/'tokens.rs'
    s=p.read_text()
    def splice(start,end,replacement):
        nonlocal s
        a=s.index(start)
        b=s.index(end,a)
        s=s[:a]+replacement+s[b:]
    splice('    shadow: Arc<crate::census::ShadowEdit>', '    has_omitted_styles: bool,', '''    styles: Arc<Styles>,
    shadow_used: bool,
    scripts: EditScripts,
''')
    splice('        let paired=k::web_design_pair_color', '        Ok(Some(next))', '''        let Some(styles) = self.styles.pair(scheme).map_err(|e|design_refused(e,""))? else {return Ok(None)};
        let mut next=self.clone();
        next.styles=Arc::new(styles);
''')
    splice('    Shape {\n        shadow: Arc::new(census.shadow_edit', '        has_omitted_styles: census.', '''    let shadow=census.shadow_edit.take().expect("edit shadow census");
    let mut styles=Styles::default();
    styles.add(1,b"",&std::mem::take(&mut census.edit_environment));
    for (file,css) in std::mem::take(&mut census.edit_mode_css) {
        styles.add(2,file.as_bytes(),&css);
    }
    for file in std::mem::take(&mut census.paired_documents) {
        styles.add(16,file.as_bytes(),"");
    }
    for (id,css) in shadow.alternatives {
        styles.add(32,&id.to_be_bytes(),&css);
    }
    for (file,css) in std::mem::take(&mut census.edit_sheets) {
        styles.add(128,file.as_bytes(),&css);
    }
    Shape {
        styles:Arc::new(styles),
        shadow_used:shadow.used,
        scripts: census.edit_scripts.take().expect("edit script census"),
''')
    s=s.replace('let action=k::web_design_prepare_source(original.changes(&shape,same),original.sheet(&shape),false).unwrap()',
                'let (changes,sheet)=original.assess(&shape,same);\n        let action=k::web_design_prepare_source(changes,sheet,false).unwrap()')
    s=s.replace('let changes=original.changes(&edited,','let (changes,sheet)=original.assess(&edited,').replace('changes,original.sheet(&edited),','changes,sheet,')
    p.write_text(s)
    p=folder/'bridge.rs'
    s=p.read_text()
    splice('impl Shape {','fn design_refused(','''include!("design_styles.rs");
impl Shape {
    fn assess(&self, other:&Self, same:bool) -> (u32,u32) {
        self.styles.assess(&other.styles,same,self.has_omitted_styles!=other.has_omitted_styles,other.shadow_used)
    }
    fn css(&self,action:i32) -> Option<String> {
        (action==1).then(||self.styles.document())
    }
}

''')
    p.write_text(s)
    shutil.copyfile(here/'styles.rs',folder/'design_styles.rs')
    (folder/'lib.rs').touch()

def add_errors(dest):
    """Only the native link uses this bridge, after the shape substitution."""
    import re
    folder=dest/'web/src'
    p=folder/'bridge.rs'
    s=p.read_text()
    s=s[:s.index('fn design_refused(')]
    s=s.replace('include!("messages.rs");','include!("errors.rs");')
    s=s[:s.index('        5 => Err(')]+'''        n @ 5..=7 => Err(refusal(2,n as i32,0,"")),
'''+s[s.index('        s => panic!("unexpected transition'):]
    p.write_text(s)
    shutil.copyfile(here/'errors.rs',folder/'errors.rs')
    p=folder/'tokens.rs'
    s=p.read_text()
    for code,phrase in [(1,'since the page was published'),(2,'during preparation')]:
        pattern=r'format!\(\s*"\{\} changed '+phrase+r';[^"]+",\s*name.display\(\)\s*\)'
        s,n=re.subn(pattern,f'refusal(4,{code},0,&name.to_string_lossy())',s)
        assert n==1
    for phrase,kind in [('The selected source is outside','4,-4'),("The page's selected design changed",'3,2'),('The launched app did not load','3,3')]:
        s,n=re.subn('"'+phrase+r'[^"]+"\.into\(\)',f'refusal({kind},0,"")',s)
        assert n==1
    s,n=re.subn(r'\.ok_or\(\s*"The page has no selected design[^"]+",\s*\)', '.ok_or_else(||refusal(3,1,0,""))',s)
    assert n==1
    p.write_text(s)
    (folder/'lib.rs').touch()
