"""Bypass private bodies in the scratch copy, retaining the Rust data projections."""
from pathlib import Path
import runpy


def part(name):
    return Path("oracle/adapter",name+".rs").read_text()


def replace(s,a,b,new):
    i=s.index(a)
    return s[:i]+new+s[s.index(b,i+len(a)):]


def undo(s):
    s=replace(s,"    pub(super) fn undo_head","    fn undo(","")
    s=replace(s,"    undid: Option<usize>,","trait InverseInputs","    link: k::SesHostLink,\n}\n\n"+part("undo")+"\n")
    s=s.replace("inverse.undid = Some(index);","inverse.link = k::ses_host_saved_link(index as u64+1,false).unwrap();")
    s=s.replace("        let Some(UndoEdit::Splice(saved)) = &self.source else {",
        """        assert!(k::ses_host_saved(matches!(self.source,Some(UndoEdit::Splice(_))),false,false).unwrap());
        let Some(UndoEdit::Splice(saved)) = &self.source else {""")
    s=s.replace("        let Some(UndoEdit::Splice(saved)) = &accepted.source else {",
        """        let check=style::parts::expect(matches!(accepted.source,Some(UndoEdit::Splice(_))),expect,&accepted.id);
        if check==1 {""")
    s=s.replace("        let forward = &saved.splice;","        let forward = &accepted.saved().splice;")
    s=s.replace("if expect.is_some_and(|id| id != accepted.id)", "if check==2")
    s=replace(s,'format!("The last edit cannot','\n                )','message(2,name,"",None,0,0),')
    s=replace(s,'format!(\n                        "The next edit','\n                )',
              'message(3,&accepted.id,&forward.file,None,forward.start,end),')
    s=replace(s,"        let before = inputs","        inverse.link",part("inverse"))
    s=replace(s,"        carrier.ready()","        Ok(Said::Edited",part("send"))
    s=replace(s,"    let mut message = format!","    style::edit_refused(",
              "    let message=message(4,file,edit,recovery,0,0);\n")
    s=replace(s,'format!("This session has no accepted','\n        )','message(1,name,"",None,0,0),')
    s=s.replace('if name.split(\'#\').next() != Some("web") {','''let prefix=&name[..name.ceil_char_boundary(4)];
        let route=k::ses_host_undo(prefix.as_bytes(),held.is_some(),
            held.as_ref().is_some_and(|h| matches!(h.host,Launched::InPlace(_))), self.app.is_some()).unwrap();
        if route==1 {''')
    s=replace(s,"        let Some(held) = held else","        let prior = held.journal.len();",'''        if route==2 { return nothing_to_undo(Revisions::default(),name); }
        if route==3 { return Err(Refused::new(Code::Malformed,"the session holds no app source")); }
        assert_eq!(route,4);
        let held=held.unwrap();
        let app=self.app.as_deref().unwrap();
''')
    return s.replace("if held.journal.len() != prior {",
        "if k::ses_host_shift(prior as u64,held.journal.len() as u64,true,true).unwrap() {")


def style(s):
    s=s.replace("impl Held {",part("common")+"\npub(super) mod parts {\n"+part("parts")+"\n}\nimpl Held {",1)
    s=replace(s,"        let (\n            Record::SetStyle","        let refused = |at",'''        let dir=app.and_then(Path::parent);
        let in_place=matches!(self.host,Launched::InPlace(_));
        let mode=k::ses_host_style(matches!(record,Record::SetStyle { .. }),self.refuses(&record).is_some(),
            dir.is_some(),in_place,selected.is_some(),self.host.staged().is_some(),self.host.staged_at().is_some()).unwrap();
        if mode==0 { return json(self.send(record)).map(Said::Host); }
        if mode==1 {
            return Err(Refused::new(Code::Malformed,
                "the session acts for no app directory, so it holds no source to edit"));
        }
        let dir=dir.unwrap();
        let Record::SetStyle{test_id,property,value}=&record else { unreachable!() };
        let mut offer=Offer::new(mode);
''')
    s=s.replace("        let in_place = matches!(self.host, Launched::InPlace(_));","")
    s=s.replace("let edit = if in_place {","let edit = if mode==2 {")
    s=s.replace("let sent = if in_place || selected.is_some() {","let sent = if offer.journal==1 {")
    s=s.replace("if exact_session_host::revision(dir).map_err(malformed)? != carrier.about().design {",
        """let revision=exact_session_host::revision(dir).map_err(malformed)?;
            let (a,b)=parts::comparison(revision.as_bytes(),carrier.about().design.as_bytes());
            let check=k::ses_host_revision(a,b,
                u8::from(permit.is_some_and(crate::paint_requests::Permit::superseded))).unwrap();
            assert!(check<=2,"invalid K revision verdict");
            if check==1 {""")
    s=s.replace("if permit.is_some_and(crate::paint_requests::Permit::superseded) {","if check==2 {")
    s=s.replace("let claim = ||", "assert_eq!(offer.finish(0,0),5);\n            let claim = ||")
    s=s.replace("if matches!(taken.result, Ok(Answered::StyleSet(_))) {",
                "if offer.answer(&taken)==7 {",1)
    s=s.replace("                    self.shift_selection(prior,",
                "                    assert_eq!(offer.finish(1,0),24);\n                    self.shift_selection(prior,",1)
    s=s.replace("                    return Err(refusal.into());\n                }",
                "                    return Err(refusal.into());\n                }\n                assert_eq!(offer.finish(0,0),20);")
    s=s.replace("} else if selected.is_some() || self.host.staged().is_some() {","} else if matches!(mode,3..=5) {")
    s=s.replace("match self.host.staged_at() {","match mode {").replace("Some(carrier) => {\n                            carrier.staged_style_at",
                "3 => {\n                            self.host.staged_at().unwrap().staged_style_at")
    s=s.replace('None => {\n                            let name', '_ => {\n                            let name')
    s=replace(s,'format!("\x60{name}\x60 cannot stage',',\n                            ).fix','message(6,name,"",None,0,0)')
    s=s.replace("            match accepted {","            match (offer.finish(u32::from(accepted.is_err()),0),accepted) {",1)
    s=s.replace("                Ok(StyleAccepted {","                (20,Ok(StyleAccepted {")
    s=s.replace("                }) => {\n                    self.at = at;","                })) => {\n                    self.at = at;")
    s=s.replace("                Err((at, diagnostic)) => {","                (21,Err((at, diagnostic))) => {")
    s=s.replace("            }\n        } else {\n            self.ensure_replayable",
                "                _ => unreachable!(),\n            }\n        } else {\n            self.ensure_replayable")
    s=replace(s,"            self.ensure_replayable(prior)","            // Staged before",'''            let checked=self.ensure_replayable(prior);
            match offer.finish(u32::from(checked.is_err()),0) {
                24 => return Err(Refused::new(Code::EditRefused,message(7,&checked.unwrap_err(),"",None,0,0))),
                1 => (),
                _ => unreachable!(),
            }
''')
    s=replace(s,"            let taken = self.host.send(record.clone());","                        if restore.is_err() {",'''            assert_eq!(offer.finish(0,0),5);
            let taken = self.host.send(record.clone());
            if offer.answer(&taken)==8 {
                let observed = Self::observe(&mut self.host);
                let accepted = match offer.finish(u32::from(observed.is_err()),0) {
                    9 => {
                        let written=staged.commit().map_err(String::from);
                        match offer.finish(u32::from(written.is_err()),0) {
                            20 => observed,
                            10 => Err(written.unwrap_err()),
                            _ => unreachable!(),
                        }
                    }
                    10 => observed,
                    _ => unreachable!(),
                };
                let (at, mut reached) = match accepted {
                    Ok(accepted) => accepted,
                    Err(error) => {
                        let restore=self.reopen_by_records(self.journal.len());
                        let terminal=offer.finish(u32::from(restore.is_err()),0);
                        let refusal=Refused::new(Code::EditRefused,
                            message(8,&error,"",restore.as_ref().err().map(|s|s.as_str()),0,0));
''')
    s=s.replace("if restore.is_err() {","if terminal==27 {")
    s=replace(s,"        match &taken.result {","        self.shift_selection(prior,",'''        match offer.op() {
            20 => (),
            21 => return json(taken).map(Said::Host),
            22 => return edit_refused(self.at, protocol_refusal("set-style",taken.result.as_ref().unwrap())),
            _ => unreachable!(),
        }
''')
    s=s.replace("if prior == self.journal.len() {",
        "if !k::ses_host_shift(prior as u64,self.journal.len() as u64,true,true).unwrap() {")
    s=s.replace("if next.as_ref() != Some(identity) {",
        "if k::ses_host_shift(prior as u64,self.journal.len() as u64,true,next.as_ref()!=Some(identity)).unwrap() {")
    s=replace(s,"        let (test_id, selected) = match test_id","        self.sent += 1;",'''        let host=self.held.get(name);
        let refuses=host.is_some_and(|h|h.host.about().refuses.iter().any(|verb|verb=="select"));
        let identity=host.and_then(|h|h.selection.last()).and_then(|(_,id)|id.as_ref());
        let target=match k::ses_host_select(test_id.is_some(),host.is_some(),refuses,identity.is_some()).unwrap() {
            1 => Ok((test_id.unwrap(),None)),
            2 => Err(crate::edit::no_selection("No node is selected")),
            3 => Err(host.unwrap().host.about().refusal("select")),
            4 => self.style_selection(name,app.as_deref()).map(|(label,site)|(label,Some(site))),
            _ => unreachable!(),
        };
        let (test_id,selected)=match target {
            Ok(target) => target,
            Err(diagnostic) => return edit_refused(self.held.get(name)
                .map_or_else(Revisions::default,|held|held.at),diagnostic),
        };
''')
    s=replace(s,"        let host = self\n            .held","        let selected = held(current)",'''        let host=self.held.get_mut(name).unwrap();
        let identity=host.selection.last().unwrap().1.as_ref().unwrap();
        let read=host.host.send(Record::SelectNode(Candidate::Site(identity.clone())));
        let current=match (read_tag(&read.result,false),read.result) {
            (1,Ok(Answered::SelectionRead(found))) =>
                Selection::from_read(found,read.at.presented).map_err(protocol_error)?,
            (2,Ok(Answered::SelectionStale(stale))) => Selection::Stale(stale),
            (4,Ok(other)) => return Err(protocol_refusal("select",&other)),
            (0,Err(diagnostic)) => return Err(*diagnostic),
            _ => unreachable!(),
        };
''')
    s=replace(s,"        let (file, site) = match host.host.send","        selected_site(app",'''        let reply=host.host.send(record).result;
        let (file,site)=match (read_tag(&reply,true),reply) {
            (3,Ok(Answered::Inspected{file,site})) => (file,site),
            (0,Err(diagnostic)) => return Err(*diagnostic),
            (4,Ok(other)) => return Err(protocol_refusal("inspect",&other)),
            _ => unreachable!(),
        };
''')
    return replace(s,"    protocol_error(format!","\n}","    protocol_error(message(5,verb,&format!(\"{answer:?}\"),None,0,0))")


def install(tree,dest):
    # Reuse the lead's archive installer without changing any other module.
    api=runpy.run_path("../checks/oracle/adapter/install.py")
    api["install"].__globals__["overlays"]=lambda tree: {}
    api["install"](tree,dest)
    for name,transform in [("style",style),("undo",undo)]:
        path=tree/"session/src/hosts"/(name+".rs")
        path.write_text(transform(path.read_text()))
