"""Replace private bodies in a disposable workspace. Never edit the oracle."""
from pathlib import Path
import importlib.util, shutil

def piece(name):
    return Path('oracle/adapter',name+'.rs').read_text()

def cut(s,begin,end,new):
    i=s.index(begin)
    return s[:i]+new+'\n'+s[s.index(end,i):]

def selection(s):
    s=cut(s,'#[derive(Default)]','impl<E:',piece('history'))
    s=cut(s,'        let (keys, place, use_id) =','        Ok(Selection::Mounted',piece('scan'))
    s=cut(s,'        let mut matching = uses.calls()', '        Ok(Ok(Some(id)))',piece('rebind'))
    s=cut(s,'        let Some(caller) = &held.call','        let sources = self.authored()?;',"""
        let same=held.use_id.and_then(|id|caller_place(locations,id));
        let fast=k::ses_select_use(held.call.is_some(),changed_graph.is_some(),
            plan_digest==Some(locations.0.plan_digest()),same.as_ref()==held.call.as_ref().map(|c|&c.place),
            held.use_id.map_or(0,|x|x as u64+1)).unwrap();
        if fast>=0 {return Ok(Ok(fast.checked_sub(1).and_then(|n|u32::try_from(n).ok())))}
        let caller=held.call.as_ref().unwrap();""")
    s=cut(s,'        let edits = self','        for (_, shift)',"""
        let cursors=self.source_shifts.iter().map(|(n,_)|*n as u64).collect::<Vec<_>>();
        let edits=k::ses_select_shift(&cursors,recorded.after.1 as u64).unwrap() as usize;""")
    s=cut(s,'        if revision.starts_with','                return Err(refuse(format!',"""
        let current=self.engine.development_locations().and_then(|(table,_)|table.contract_revision());
        let route=k::ses_select_locate(revision.as_bytes(),current.unwrap_or_default().as_bytes()).unwrap();
        if route!=1 {
            if route==2 {""")
    s=cut(s,'                if !self.selection.0.last()', '                    self.selection.push(','''
                let last=self.selection.0.last();
                if k::ses_select_adopt(true,true,last.and_then(|e|e.mount.as_ref())==Some(&identity),
                    last.is_some_and(|e|e.caller_graph==caller_graph),
                    last.is_some_and(|e|e.plan_digest==plan_digest)).unwrap() {''')
    s=s.replace('if current.is_some() {','if k::ses_select_query(1,current.is_some()).unwrap()==3 {')
    s=cut(s,'        if self.seen.presented != expected.presented','            return Err(','''
        let rev=if self.seen.presented==expected.presented {self.authored()?.revision()} else {""};
        if !k::ses_select_read(expected.presented,self.seen.presented,expected.source_revision.as_bytes(),rev.as_bytes()).unwrap() {''')
    s=s.replace('        let file = files','''        match k::ses_select_site(files.len().try_into().unwrap(),site.source.file,
            site.instance.as_ref().map_or(0,|i|i.source.file),site.instance.is_some()).unwrap(){
            1=>return Err("the site's source is absent; reopen the app".into()),
            2=>return Err("the caller's source is absent; reopen the app".into()),
            _=>{}
        }
        let file = files''')
    return s

def style(s):
    s='use ses_bindings as k;\n'+s.replace('//!','//')
    s=cut(s,'    pub(super) fn source_at','    /// A typed edit',piece('replay'))
    s=s.replace('if before.text("app.contract")? != edit.before {','if !k::ses_style_graph(true,before.text("app.contract")?.as_bytes(),edit.before.as_bytes()).unwrap() {')
    s=cut(s,'        let only_token_edits','        let saved_design',"""
        let tags=self.between.iter().map(|(_,entry)|match entry.call(){
            Some(Op::Studio{op:exact_studio::api::Op::Edit{..},..})=>4,_=>0,
        }).collect::<Vec<_>>();
        let only_token_edits=k::ses_style_design(&tags,self.design.is_some(),self.kept.is_some()).unwrap();""")
    s=cut(s,'        self.source = Some(match','        self.journal_call_at',"""
        let (status,written)=match &self.source {
            None=>(0,&[][..]), Some(TrackedFile::UnchangedOutside{written,..})=>(1,written.as_slice()),_=>(2,&[][..])
        };
        self.source=Some(match k::ses_style_track(status,edit.before.as_bytes(),written).unwrap(){
            0=>TrackedFile::UnchangedOutside{opened:edit.before.into_bytes(),written:edit.after.into_bytes()},
            1=>{
                let Some(TrackedFile::UnchangedOutside{opened,..})=self.source.take() else{unreachable!()};
                TrackedFile::UnchangedOutside{opened,written:edit.after.into_bytes()}
            }
            _=>TrackedFile::ExternallyChanged
        });
        let source=match k::ses_style_source(edit.argument_replacement.is_some(),edit.declaration.is_some()).unwrap(){
            2=>Some(SourceEdit::Argument(place.clone(),edit.argument_replacement.unwrap())),
            1=>Some(SourceEdit::Declaration(edit.declaration.unwrap())),_=>None
        };""")
    return s

def install(tree,work):
    spec=importlib.util.spec_from_file_location('link','../checks/oracle/adapter/install.py')
    link=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(link)
    shutil.copyfile(work/'libpick.a',work/'libsession.a')
    shutil.copyfile(work/'pick.rs',work/'session.rs')
    src=tree/'session/src'
    link.overlays=lambda tree:{'board.rs':piece('board'),
        'selection.rs':selection((src/'selection.rs').read_text()),
        'state/style.rs':style((src/'state/style.rs').read_text())}
    link.install(tree,work)
