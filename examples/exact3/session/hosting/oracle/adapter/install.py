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

    between('type ReleaseKey =','fn remember_releases', (adapters/"hosts.rs").read_text()+'\n')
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
            let slot=k::ses_host_find(&mut index.rows,&index.buckets,self.released.len() as u32,&capability(c),false).unwrap();
            return slot.checked_sub(1).map(|p|p as usize)
        }
        self.released.iter().position(|x|x==c)
    }

''')
    between('            for capability in held.released.drain','            held.truncate_journal(n);','''
            held.released.truncate(released);
            let index=&mut scope.releases;
            if !index.buckets.is_empty(){
                assert!(k::ses_host_reindex(&mut index.rows,&mut index.buckets,released as u32).unwrap());
            }
''')
    between('                old.capability.ticket == new.capability.ticket','            })\n            .map(|(old, new)|','''
                k::ses_host_alias(&capability(&old.capability),&capability(&new.capability),same_request(old,new)).unwrap()
''')
    change('    journal: Vec<Sent>,','    journal: Vec<Sent>,\n    k_points: Points,')
    change('                journal,\n','                journal,\n                k_points: Points::default(),\n')
    between('        let mut at = self.points[self.journal.len()].0;','        if sent.is_edit() {','''
        let n=self.journal.len();
        let reached=reached.into();
        let mut answer=0;
        if let Some(scope)=&mut self.replay {
            let point=self.host.calls().expect("scoped replay host").replay_point();
            answer=point.answer;
            if n==0 {
                self.k_points.points=vec![k::ses_host_initial(self.points[0].0,scope.points[0].0.answer,scope.points[0].1 as u32).unwrap()];
            }
            scope.points.push((point,self.released.len()));
        }
        let p=self.k_points.append(n,self.points[0].0,sent.projection().0,&sent.digest_input(),
            matches!(reached,PointReached::Observed(_)),answer,self.released.len());
        self.first_secure_type=p.first_secure.checked_sub(1).map(|i|i as usize);
        self.points.push((p.checkpoint.digest,reached));
''')
    between('        match sent {\n            Sent::SecureType =>','        self.journal.push(sent);','')
    change('        self.journal.truncate(n);','''        self.k_points.events.truncate(n);
        self.k_points.points.truncate(n+1);
        self.journal.truncate(n);''')
    change('api::checkpoint(n as u64, self.points[n].0)','''{
            let mut buf=[0;37];
            let point=k::SesCheckpoint{turns:n as u64,digest:self.points[n].0};
            let count=k::ses_host_checkpoint(point,&mut buf).unwrap();
            String::from_utf8(buf[..count as usize].to_vec()).unwrap()
        }''')
    between('        let mut parts = Path::new(name).components();','            return Err(Refused::new(','''        let prefix=k::ses_host_carrier(name.as_bytes()).unwrap();
        if prefix==u32::MAX {
''')
    change('            let carrier = name.split(\'#\').next().unwrap_or(name);\n            if !self.hosts.carries(carrier) {\n                return Err(failed',
           '            let carrier = &name[..prefix as usize];\n            if !self.hosts.carries(carrier) {\n                return Err(failed')
    change('crate::digest(0, name.as_bytes())','k::ses_host_digest(0,name.as_bytes()).unwrap()')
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
    change('(api::parse_checkpoint(id).map(|c| c.0 as usize))','Some(k::ses_host_known(id.as_bytes(),held.journal.len() as u32).unwrap() as usize)')
    between('            let first = held.reads.partition_point','            let check = ReplayCheck {','''
            let points=held.reads.iter().map(|r|r.0 as u32).collect::<Vec<_>>();
            let range=k::ses_host_reads(&points,n as u32).unwrap();
            let first=range.first as usize;
            let end=first+range.count as usize;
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
    hosts.write_text(text)
