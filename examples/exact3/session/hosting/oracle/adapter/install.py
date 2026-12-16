"""Install generated FFI and the narrow overlay in an isolated Cargo workspace."""
from pathlib import Path
import hashlib
import shutil


def install(tree, dest):
    session=tree/"session"
    bindings=session/"ses_bindings"
    bindings.mkdir()
    (bindings/"Cargo.toml").write_text("""[package]
name = "ses_bindings"
version = "0.1.0"
edition = "2021"
[lib]
path = "lib.rs"
""")
    shutil.copyfile(dest/"hosting.rs",bindings/"lib.rs")
    # Several disposable workspaces share a Cargo target. A cached build
    # script must never point into a previous workspace or link its K.
    archive=dest/"libhosting.a"
    name="session_"+hashlib.sha256(archive.read_bytes()).hexdigest()
    shutil.copyfile(archive,bindings/("lib"+name+".a"))
    (bindings/"build.rs").write_text('''fn main() {
    println!("cargo:rustc-link-search=native={}",std::env::var("CARGO_MANIFEST_DIR").unwrap());
    println!("cargo:rustc-link-lib=static=ARCHIVE");
    println!("cargo:rerun-if-changed=libARCHIVE.a");
}
'''.replace("ARCHIVE",name))
    manifest=session/"Cargo.toml"
    manifest.write_text(manifest.read_text().replace("[dependencies]\n",
        '[dependencies]\nses_bindings = {path = "ses_bindings"}\n',1))
    lock=tree/"Cargo.lock"
    body=lock.read_text()
    i=body.index("dependencies = [",body.index('name = "exact-session"'))+len('dependencies = [')
    lock.write_text(body[:i]+'\n "ses_bindings",'+body[i:]+
        '\n[[package]]\nname = "ses_bindings"\nversion = "0.1.0"\n')
    src=session/"src"
    adapters=Path("oracle/adapter")
    replay=src/"hosts/replay.rs"
    text=replay.read_text()
    replay.write_text(text[:text.index("impl ReplayLaunch")] + (adapters/"replay.rs").read_text() +
                      text[text.index("#[cfg(test)]"):])
    journal=src/"hosts/journal.rs"
    text=journal.read_text()
    text=text[:text.index("impl Sent")] + (adapters/"journal.rs").read_text() + text[text.index("impl super::Running"):]
    text=text.replace("Answered, CapabilityInfo, Completion", "Answered, Completion")
    journal.write_text(text.replace('format!("{entry:?}").contains(sample)',
                                   '!k::ses_host_audit(format!("{entry:?}").as_bytes(),sample.as_bytes()).unwrap()'))
    hosts=src/"hosts.rs"
    text=hosts.read_text()

    def change(a,b):
        nonlocal text
        assert text.count(a)==1,a
        text=text.replace(a,b)

    def between(a,b,new):
        start=text.index(a)
        change(text[start:text.index(b,start)],new)

    between('type ReleaseKey =','#[cfg(test)]\n#[derive(Default)]\nstruct ReleaseProbe',
            (adapters/"hosts.rs").read_text()+(adapters/"tables.rs").read_text()+'\n')
    change('use std::collections::BTreeMap;','')
    change("Revisions, StyleAccepted, Ticket, Work,", "Revisions, StyleAccepted, Work,")
    change('    first_secure_type: Option<usize>,','')
    change('                first_secure_type: None,','')
    change('    same_request, Answer,','    Answer,')
    change('    released: Vec<CapabilityInfo>,','    released: Vec<k::SesCapability>,')
    change('self.released.push(capability.clone());','self.released.push(self::capability(capability));')
    change('releases: BTreeMap<ReleaseKey, usize>','releases: Index')
    change('releases: BTreeMap::new()','releases: Index::default()')
    between('                if let std::collections::btree_map::Entry::Vacant(entry)',
            '                    self.released.push','''                if scope.releases.remember(capability,self.released.len()) {
''')
    between('    fn release_position(&self','    fn reached(&mut self','''
    fn release_position(&mut self,c:&CapabilityInfo)->Option<usize> {
        let c=self.aliases.issued(c);
        if let Some(scope)=&mut self.replay {
            if self.released.is_empty(){return None}
            let index=&mut scope.releases;
            let slot=k::ses_host_find(&mut index.rows,&index.buckets,self.released.len() as u32,&c,false).unwrap();
            return slot.checked_sub(1).map(|p|p as usize)
        }
        k::ses_host_position(&self.released,&c).unwrap().checked_sub(1).map(|p|p as usize)
    }

''')
    between('            for capability in held.released.drain','            held.truncate_journal(n);','''
            held.released.truncate(released);
            let index=&mut scope.releases;
            if !index.buckets.is_empty(){
                assert!(k::ses_host_reindex(&mut index.rows,&mut index.buckets,released as u32).unwrap());
            }
''')
    change('    points: Vec<(ReplayPoint, usize)>,','')
    change('    points: Vec<(u64, PointReached)>,','    points: Vec<PointReached>,\n    k_points: Points,')
    change('            let replay = host.calls().map(|replay| {','''            let start=host.calls().map(|carrier|carrier.replay_point());
            let replay=start.map(|_| {''')
    change('                    points: vec![(replay.replay_point(), 0)],','')
    change('let points = vec![(initial, PointReached::Observed(Reached::default()))];',
           'let points=vec![PointReached::Observed(Reached::default())];')
    change('                journal,\n','                journal,\n                k_points: Points::new(initial,start),\n')
    between('            held.points[0].1 = held.reached()', '            held.attach_wake(', '''            held.points[0]=held.reached().map_err(failed)?.into();
            held.k_points.points[0].released=held.released.len() as u64;
''')
    between('        match self.points[point].1 {','    fn observation(', '''        self.k_points.points[point].observation as usize
    }

''')
    change('self.points[self.reached_at(point)].1','self.points[self.reached_at(point)]')
    change('&self.points[reached_at].1','&self.points[reached_at]')
    change('&held.points[reached_at].1','&held.points[reached_at]')
    between('        let mut at = self.points[self.journal.len()].0;','        if sent.is_edit() {','''
        let reached=reached.into();
        let at=self.replay.as_ref().map(|_|self.host.calls().expect("scoped replay host").replay_point());
        self.k_points.append(sent.projection().0,&sent.digest_input(),
            matches!(reached,PointReached::Observed(_)),at,self.released.len());
        self.points.push(reached);
''')
    between('        match sent {\n            Sent::SecureType =>','        self.journal.push(sent);','')
    change('                previous: self.edits.last().and_then(|edit| edit.head),\n            });','''                previous: self.edits.last().and_then(|edit| edit.head),
            });
            let edit=self.edits.last().unwrap();
            let saved=matches!(edit.source,Some(UndoEdit::Splice(_)));
            // The sibling module exposes its private argument flag only
            // through this accessor. It receives exactly one payload.
            let argument=undo::argument_splice(std::slice::from_ref(edit),edit.point-1).is_some();
            self.k_points.edits.push(k::ses_hosting_edit_row(edit.point as u64,saved,argument).unwrap());''')
    between('        self.edits.retain(|edit| edit.point <= n);','    fn note_answers(','''
        self.edits.truncate(self.k_points.rewind(n));
        self.journal.truncate(n);
    }

''')
    between('            if scope\n                .points','                let Reopened { at, url, work } = replay.observe()?;', '''            if k::ses_host_progress(self.k_points.points.last().unwrap(),replay.replay_point().answer).unwrap() {
''')
    change('if let Some(scope) = &self.replay {\n            let replay = self.host.calls()', 'if self.replay.is_some() {\n            let replay = self.host.calls()')
    change('            let points = &mut scope.points;','')
    change('let (point, released) = points[n];','let (point,released)=held.k_points.replay(n);')
    change('            points.truncate(n + 1);','')
    change('api::checkpoint(n as u64, self.points[n].0)','''{
            let mut buf=[0;37];
            let count=k::ses_host_checkpoint(self.k_points.points[n].checkpoint,&mut buf).unwrap();
            String::from_utf8(buf[..count as usize].to_vec()).unwrap()
        }''')
    between('        let mut parts = Path::new(name).components();','            return Err(Refused::new(','''        let prefix=k::ses_host_carrier(name.as_bytes()).unwrap();
        if prefix==u32::MAX {
''')
    change('            let carrier = name.split(\'#\').next().unwrap_or(name);\n            if !self.hosts.carries(carrier) {\n                return Err(failed',
           '            let carrier = &name[..prefix as usize];\n            if !self.hosts.carries(carrier) {\n                return Err(failed')
    change('crate::digest(0, name.as_bytes())','k::ses_hosting_digest(0,name.as_bytes()).unwrap()')
    change('if record == Record::Close {','let route=k::ses_host_record(record_tag(&record)).unwrap();\n        if route==6 {')
    change('if let Record::SetToken { .. } = record {','if route==4 {')
    change('if let Record::SetStyle { .. } = record {','if route==5 {')
    between('        let answer = match record {','        let progress = held.note_answers();','''
        let answer=match (route,record) {
            (7,_)=>Err("the session relaunches hosts".into()),
            (1,r)=>held.event(Sent::Record(r)),
            (2,Record::Reply{capability,reply})=>match held.release_position(&capability) {
                Some(n)=>held.reply(n,reply),
                None=>Ok(held.send(Record::Reply{capability,reply})),
            },
            (3,Record::Texts(id))=>{
                let answer=held.send(Record::Texts(id.clone()));
                read=Some(id);
                Ok(answer)
            }
            (0,r)=>Ok(held.send(r)),
            _=>unreachable!(),
        };
''')
    change('(api::parse_checkpoint(id).map(|c| c.0 as usize))','(id.len()<=37).then(||k::ses_host_known(id.as_bytes(),held.journal.len() as u64).unwrap() as usize)')
    between('            let first = held.reads.partition_point','            let check = ReplayCheck {','''
            let mut first=0;
            let mut count=0;
            // A page can end in the middle of repeated reads of one point.
            for page in held.reads.chunks(PAGE) {
                let points=page.iter().map(|r|r.0 as u64).collect::<Vec<_>>();
                let range=k::ses_host_reads(&points,n as u64).unwrap();
                first+=range.first as usize;
                count+=range.count as usize;
                if range.first as usize+(range.count as usize)<page.len(){break}
            }
            let end=first+count;
''')
    between('                let released = held.released.iter().any','            (Ok(Answered::Texts(texts)), Until::Shows','''
                let released=held.released.iter().map(|c|c.ticket).collect::<Vec<_>>();
                let outstanding=work.iter().map(|w|w.capability.ticket).collect::<Vec<_>>();
                match k::ses_host_holds(&released,&outstanding,wanted).unwrap() {
                    0=>Ok(format!("request {wanted} settled")),
                    1=>Err(format!("request {wanted} outstanding")),
                    2=>Err(format!("no request {wanted} was released")),
                    _=>unreachable!(),
                }
            }
''')
    between('        let name = subject\n            .strip_suffix','        let held = self.held.get_mut(name).ok_or_else','''
        let n=k::ses_host_build(subject.as_bytes()).unwrap();
        if n==u32::MAX {return Err("name a target as <host>/publication".into())}
        let name=&subject[..n as usize];
''')
    between('        if held.unrestored.is_some() {','        let carrier = held.host.calls().expect','''
        let active=held.replay.as_ref().and_then(|s|s.wake.as_ref()).map_or(0,|key|Arc::as_ptr(key) as usize as u64);
        if !k::ses_host_hear(active,Arc::as_ptr(key) as usize as u64,held.unrestored.is_some()).unwrap() {
            return
        }
''')
    between('        let Launched::InPlace(carrier) = &mut self.host else {\n            unreachable!("only a kept carrier can offer an edit")',
            '    fn observe(host:',(adapters/"offer.rs").read_text()+"\n")
    between('                return crate::condition::presented(', '            }\n            Until::Settled','''
                let mut buf=[0;192];
                let status=k::ses_host_presented(at.applied,at.presented,wanted.unwrap_or(0),wanted.is_some(),&mut buf).unwrap();
                let seen=String::from_utf8(buf[..status as u32 as usize].to_vec()).unwrap();
                return if status>>32==0 {Ok(seen)} else {Err(seen)}
''')
    change('        let admitted = (|| {\n            match until {','''        let (kind,bound)=match until {
            Until::State{..}=>(0,false), Until::Presented(w)=>(1,w.is_some()),
            Until::Shows{..}=>(2,false), Until::Settled(_)=>(3,false),
        };
        let probe=k::ses_host_admit_wait(kind,bound).unwrap();
        let admitted = (|| {
            match until {''')
    change('Until::Presented(wanted) if wanted.is_none() =>','Until::Presented(wanted) if probe==23 =>')
    change('                Until::State { read, .. } => {','                Until::State { read, .. } if probe==1 => {')
    change('        if result.is_ok() {\n            let mut retired = std::mem::replace(&mut self.host, candidate);','''        let mut retire=[0];
        let winner=k::ses_host_replace(result.is_ok(),1,2,&mut retire).unwrap();
        if winner==2 {
            let mut retired = std::mem::replace(&mut self.host, candidate);''')
    between('            let path = match event {','            return Err(format!(\n                "The checkpoint predates','''
            let (tag,verb)=event.projection();
            let path=match (k::ses_hosting_saved(tag,verb).unwrap(),event) {
                (0,_)=>continue,
                (1,Sent::Styled(_,file,_))=>file.as_str(),
                (2,Sent::Inverse(_,index))=>self.edits[*index].saved().splice.file.as_str(),
                (3,_)=>"app.forma",
                _=>unreachable!(),
            };
''')
    between('        if let Some(Err(message)) = known(held).map', '            let replay = held.host.calls().expect','''
        let target=known(held);
        let cut=held.k_points.points.last().unwrap().first_secure;
        let wanted=target.unwrap_or(0) as u64;
        let blocked=k::ses_host_barrier(cut.saturating_sub(1),wanted,cut!=0 && target.is_some()).unwrap();
        let readiness=if blocked {Ok(())} else {held.ready()};
        let route=k::ses_host_reopen(target.is_some(),readiness.is_err(),held.replay.is_some(),
            matches!(held.host,Launched::InPlace(_)),cut,wanted).unwrap();
        if route==1 {
            self.sent+=1;
            return Err(not(held.ensure_replayable(target.unwrap()).unwrap_err()));
        }
        if route==2 {return Err(readiness.unwrap_err())}
        let n=target.ok_or(Refused::new(Code::UnknownCheckpoint,message))?;
        self.sent+=1;
        let reached_at=held.reached_at(n);
        if route==4 {
            let scope=held.replay.as_mut().unwrap();
''')
    change('        if matches!(held.host, Launched::InPlace(_)) {\n            return held\n                .reopen_in_place','        if route==5 {\n            return held\n                .reopen_in_place')
    change('''        let Some(held) = self.held.get_mut(name) else {
            if query == Query::Current {''','''        let q=match &query { Query::Select(_)=>0, Query::Deselect=>1, Query::Current=>2 };
        let Some(held) = self.held.get_mut(name) else {
            if k::ses_host_selection(q,false,false,false).unwrap()==0 {''')
    change('        let result = match query.candidate(current) {','''        use exact_session_host::selection::Candidate;
        let next=match (k::ses_host_selection(q,true,false,current.is_some()).unwrap(),&query) {
            (0,_)=>None,
            (1,Query::Select(target))=>Some(Candidate::Target(target.clone())),
            (2,_)=>Some(Candidate::Site(current.unwrap().clone())),
            _=>unreachable!(),
        };
        let result = match next {''')
    between('        if matches!(\n            (&query, &result),','                let reached = if let Launched::InPlace(carrier)','''
        // Debug omits enclosing callers. Preserve the full identity in the
        // typed Rust boundary until the host publishes its complete codec.
        let current=held.selection.last().and_then(|(_,mount)|mount.as_ref());
        let update=k::ses_host_change(q,result.is_ok(),matches!(result,Ok(Selection::Mounted(_))),
            identity.is_some(),current.is_some(),&serde_json::to_vec(&identity).unwrap(),
            &serde_json::to_vec(&current).unwrap()).unwrap();
        if update==3 {
            return Ok(Said::Selection(Err(
                "the host supplied no authored identity; reopen the host and select again".into(),
            )));
        }
        if update!=0 {
            let change=if update==1 {None} else {identity};
            {
''')
    between('        let (Record::SetToken { name, value, range }, None)', '            let d = Diagnostic::new(\n                ids::SESSION_REFUSED,\n                format!("\x60{name}\x60: use a kept','''
        let route=k::ses_host_edit(false,false,matches!(record,Record::SetToken{..}),self.refuses(&record).is_some(),
            app.is_some(),matches!(self.host,Launched::InPlace(_)),matches!(record,Record::SetToken{range:Some(_),..}),true).unwrap();
        if route==3 {return json(self.send(record)).map(Said::Host)}
        if route==4 {return Err(Refused::new(Code::Malformed,"the session acts for no app directory, so it holds no design to edit"))}
        let app=app.unwrap();
        let mut answer=None;
        let mut reached=None;
        if route==5 {return self.edit_kept_design(&app,record,permit)}
        let Record::SetToken{name,value,..}=&record else {unreachable!()};
        if route==6 {
''')
    change('        if contract::design_path(&app).is_none() {','''        if k::ses_host_edit(false,false,true,false,true,false,false,contract::design_path(&app).is_some()).unwrap()==7 {''')
    change('        if permit.superseded() {','''        if k::ses_host_edit(false,permit.superseded(),false,false,false,false,false,false).unwrap()==2 {''')
    between('                if matches!(\n                    event,\n                    Sent::Selection(_)',
            '                let answer = event.replayed(i, receipt)?;', (adapters/"replay_kept.rs").read_text())
    between('            if matches!(sent, Sent::Selection(_)) {',
            '            let answer = sent.replayed(i, receipt)?;', (adapters/"replay_plain.rs").read_text())
    change("held: BTreeMap<String, Held>","held: Registry")
    change("dir.to_path_buf(), BTreeMap::new(), 0","dir.to_path_buf(), Registry::default(), 0")
    change("in &mut task.held {","in &mut task.held.payloads {")
    change("in std::mem::take(&mut task.held) {","in std::mem::take(&mut task.held).payloads {")
    hosts.write_text(text+"\n"+(adapters/"names.rs").read_text())
