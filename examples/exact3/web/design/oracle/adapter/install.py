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

    splice('// Covered rows','#\u005bderive(Clone)]\nstruct Shape','include!("bridge.rs");\n\n')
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
        'table: table(&delta.styles,&delta.shift,&hash,None,None),')
    splice('        let scheme_changed', '        Ok(SourceEdit {','''        let action=k::web_design_prepare_source(original.changes(&shape,same),original.sheet(&shape),false).unwrap();
        if action<0 { return Err(design_refused(action,"")) }
        let table=table(&candidate.styles,&candidate.sites,&hash,None,shape.css(action).as_ref());
''')
    splice('    (color(before)', '\n}', '''    k::web_design_shift(true,true,false,false,color(before),color(next),shadow(before),shadow(next)).unwrap().then_some(())''')
    splice('        let mut table = serde_json::json!({"styles":delta', '        return Ok(TokenEdit {','''        let shape=if delta.paired_color {
            design.baseline()?.pair_color(census.edit_scheme)?.map(Arc::new)
        } else {None};
        let sheet=shape.as_ref().and_then(|s|s.css(1));
        let dials=(!delta.dial_sites.is_empty()).then(||serde_json::to_value(&delta.dial_sites).unwrap());
        let table=table(&delta.styles,&delta.shift,&prepared.inputs_sha256,dials,sheet.as_ref());
''')
    splice('    if original.environment != edited.environment', '    let paint = if reopen','''    let changes=original.changes(&edited,original.scripts.matches(&edited.scripts));
    let action=k::web_design_prepare_token_edit(changes,original.sheet(&edited),target.is_dial(),false,false).unwrap();
    if action<0 { return Err(design_refused(action,name)) }
    let reopen=action==2;
    let sheet=edited.css(action);
    let table=table(&census.styles,&census.sites,&prepared.inputs_sha256,None,sheet.as_ref());
    let shape=sheet.map(|_|Arc::new(edited.installed()));
''')
    splice('// The ordinary Forma writer', '#[cfg(test)]\n#[test]', '')
    for f in ['messages.rs','bridge.rs']:
        shutil.copyfile(here/f,dest/'web/src'/f)
    (dest/'web/src/tokens.rs').write_text(s)
    (dest/'web/src/lib.rs').touch()
    paint=(here.parents[2]/'edits/oracle/adapter/paint_ranges.rs').read_text()
    (dest/'web/src/paint_ranges.rs').write_text('use design as web_edits;\n'+paint)
