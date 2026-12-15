import os
import re,shutil
from pathlib import Path

def replace(path, name, body):
    src=path.read_text()
    m=re.search(r'\bfn '+name+r'\b[^{]*\{',src)
    assert m,name
    depth=1
    end=m.end()
    while depth:
        depth+=(src[end]=='{')-(src[end]=='}')
        end+=1
    path.write_text(src[:m.end()]+'\n'+body+'\n'+src[end-1:])

def setup(root):
    boundary=root/'store/col-boundary'
    boundary.mkdir(exist_ok=True)
    (boundary/'Cargo.toml').write_text("""[package]
name="col-boundary"
version="0.1.0"
edition="2021"
[lib]
path="lib.rs"
""")
    shutil.copyfile(root.parent/'native/col.rs',boundary/'lib.rs')
    shutil.copyfile(root.parent/'native/spans.rs',boundary/'spans.rs')
    with open(boundary/'lib.rs','a') as f: print('pub mod spans;',file=f)
    (boundary/'build.rs').write_text("""fn main() {
 let d = std::env::var("S").unwrap();
 println!("cargo:rustc-link-search=native={d}/native");
 println!("cargo:rerun-if-changed={d}/native/libcol.a");
 println!("cargo:rustc-link-lib=static=col");
 println!("cargo:rerun-if-changed={d}/native/libspans.a");
 println!("cargo:rustc-link-lib=static=spans");
}
""")
    manifest=root/'store/collection/Cargo.toml'
    manifest.write_text(manifest.read_text().replace('[dependencies]','[dependencies]\ncol-boundary={path="../col-boundary"}'))
    lock=root/'Cargo.lock'
    lock.write_text(lock.read_text().replace('name = "exact-collection"\nversion = "0.1.0"\ndependencies = [','name = "exact-collection"\nversion = "0.1.0"\ndependencies = [\n "col-boundary",')+'\n[[package]]\nname = "col-boundary"\nversion = "0.1.0"\n')
    p=manifest.parent/'src'
    shutil.copyfile('oracle/adapter/spans.rs',p/'coverage/spans.rs')
    shutil.copyfile('oracle/adapter/checkpoint.rs',p/'served_page/checkpoint.rs')
    replace(p/'storage.rs','collection_prefix','let mut dst=[0;6]; assert_eq!(col_boundary::col_collection_prefix(collection,&mut dst).unwrap(),6); dst')
    for file,name,args,size in [
        ('layout','layout_key','collection','7'),
        ('storage','head_key','source','10'),
        ('storage','state_key','source','11'),
        ('storage','family_key','collection, family, ordered','11'),
        ('storage','order_prefix','collection, prefix, generation','19+prefix.len()'),
        ('storage','source_record_key','source, name, false','13+name.len()')]:
        fn='record_key' if name=='source_record_key' else name
        replace(p/(file+'.rs'),name,f'let mut dst=vec![0;{size}]; let n=col_boundary::col_{fn}({args},&mut dst).unwrap(); assert_ne!(n,0); dst.truncate(n as usize); dst')
    replace(p/'storage.rs','named_record_key','let mut dst=[0;1024];let n=col_boundary::col_record_key(source,name,true,&mut dst).unwrap(); if n==0{return Err(Refusal::WrongKey)} Ok(dst[..n as usize].to_vec())')
    for f in (manifest.parent/'tests').rglob('*.rs'):
        assert f.read_bytes()==(Path(os.environ.get('RUST_TREE',root.parent.parent/'rust'))/f.relative_to(root)).read_bytes()
    cov=p/'coverage.rs'
    replace(cov,'decode','''let mut v=[0];
        match col_boundary::col_cover_read(bytes,&mut v).unwrap() {
            0=>Err(Refusal::DamagedStore),
            code=>Ok(Self{generation:v[0],loaded:code==2})
        }''')
    replace(cov,'encode','let mut d=vec![0;9]; assert!(col_boundary::col_cover_write(self.generation,self.loaded,&mut d).unwrap()); d')
    replace(cov,'number','let mut v=[0];col_boundary::col_version(bytes,false,&mut v).unwrap().then_some(v[0]).ok_or(Refusal::DamagedStore)')
    replace(cov,'split_version','let mut v=[0];col_boundary::col_version(bytes,true,&mut v).unwrap().then(||(&bytes[..bytes.len()-8],v[0])).ok_or(Refusal::DamagedStore)')
    replace(cov,'covers','col_boundary::col_covers(&self.prefix,&self.lo,&self.hi,prefix,cut,before).unwrap()')
    orig=p/'origin/records.rs'
    replace(orig,'shape_reads_whole','col_boundary::col_shape_whole(bytes,projected).unwrap()')
    replace(orig,'check_primary','col_boundary::col_primary_valid(row.generation,row.stamp,seq,row.identity.key==row.position.key).unwrap().then_some(()).ok_or(OriginRefusal::Damaged)')
    replace(orig,'encode_head','''let mut d=vec![0;24];
        let n=col_boundary::col_origin_encode(head.seq,head.last_op.is_some(),head.last_op.map_or(0,|o|o.epoch),head.last_op.map_or(0,|o|o.counter),&mut d).unwrap();
        d.truncate(n as usize); d''')
    replace(orig,'decode_head','''let mut v=[0;3];
        let code=col_boundary::col_origin_decode(bytes.unwrap_or_default(),&mut v).unwrap();
        if code==0{return Err(OriginRefusal::Damaged)}
        Ok(OriginHead{seq:v[0],last_op:(code==2).then_some(OperationId{epoch:v[1],counter:v[2]})})''')
    page=p/'served_page.rs'
    replace(page,'paged_head','''let mut v=[0;3];
        match col_boundary::col_paged_head(head,&mut v).unwrap(){
            1=>Ok(None),
            2=>{let n=v[1] as usize;let end=v[2] as usize;
            Ok(Some((v[0],[&head[13..13+n],&head[17+n..end]],&head[end..])))},
            _=>Err(Refusal::DamagedStore)
        }''')
    replace(page,'encode_head','''let (app,name)=self.names;
        let mut dst=vec![0;49+app.len()+name.len()];
        let n=col_boundary::col_paged_encode(seq,app.as_bytes(),name.as_bytes(),&self.declaration,&mut dst).unwrap();
        (n!=0).then_some(dst).ok_or(Refusal::WrongKey)''')
    win=p/'window/run.rs'
    win.write_text(win.read_text().split('fn largest(')[0])
    replace(win,'trim','''let mut dst=[0;4];
        let [a,b]=sizes.each_ref().map(|s|s.iter().map(|&v|v as u64).collect::<Vec<_>>());
        match col_boundary::col_trim(&a,&b,u32::try_from(visible[0]).expect("collection ABI range"),u32::try_from(visible[1]).expect("collection ABI range"),center as u64,forward,&mut dst).unwrap(){
            1=>Ok([dst[0] as usize,dst[1] as usize]),
            2=>Err(Refusal::OversizeDemand(DemandSize{size:Size{actual:dst[2],limit:dst[3]},before:u32::try_from(dst[0]).expect("collection ABI range"),after:u32::try_from(dst[1]).expect("collection ABI range")})),
            _=>unreachable!()
        }''')
    spaces=p/'served_page/space.rs'
    replace(spaces,'rename','''let space=self.space.get();
        col_boundary::col_rename(&self.prefix,space,key,end).unwrap().then(||Cow::Owned(named(self.prefix,space,&key[6..])))''')
    replace(spaces,'named','''let mut dst=vec![0;11+rest.len()];
        assert!(col_boundary::col_named(&prefix,space,rest,&mut dst).unwrap());
        dst''')
    replace(spaces,'bounds','''fn key(b:Bound<&[u8]>)->Option<&[u8]>{
            match b{Bound::Included(k)|Bound::Excluded(k)=>Some(k),_=>None}
        }
        let (lo,hi)=(key(range.lo),key(range.hi));
        let code=col_boundary::col_bounds(&self.prefix,self.space.get(),lo.unwrap_or_default(),hi.unwrap_or_default(),lo.is_some(),hi.is_some()).unwrap();
        if code==0{return Err(crossing())}
        let each=|b:Bound<&'k [u8]>|b.map(|k|self.rename(k,true).unwrap_or(Cow::Borrowed(k)));
        Ok(([each(range.lo),each(range.hi)],code==2))''')
    original=spaces.read_text()
    spaces.write_text(original[:original.index('pub(super) fn job_key')]+Path('oracle/adapter/space.rs').read_text()+original[original.index('#[cfg(test)]'):])
    shutil.copyfile(root.parent/'native/writes.rs',boundary/'writes.rs')
    with open(boundary/'lib.rs','a') as f: print('pub mod writes;',file=f)
    build=boundary/'build.rs'
    build.write_text(build.read_text().replace(' println!("cargo:rustc-link-lib=static=spans");',''' println!("cargo:rustc-link-lib=static=spans");
 println!("cargo:rerun-if-changed={d}/native/libwrites.a");
 println!("cargo:rustc-link-lib=static=writes");'''))
    point=p/'point.rs'
    original=point.read_text()
    point.write_text(original[:original.index('pub(crate) struct Writes')]+Path('oracle/adapter/writes.rs').read_text()+
        'impl Writes {\n'+original[original.index('    pub(crate) fn row_payload'):original.index('    pub(crate) fn forget_mark')]+
        original[original.index('    pub(crate) fn source_records'):original.index('    pub(crate) fn orders')]+'}\n'+original[original.index('fn oversize'):])
    job=p/'reclaim/job.rs'
    original=job.read_text()
    job.write_text(original[:original.index('    pub(crate) fn encode')]+'}\n'+
        original[original.index('pub(crate) fn load'):original.index('impl Cursor {')]+Path('oracle/adapter/job.rs').read_text())
    engine=p/'lib.rs'
    original=engine.read_text()
    engine.write_text(original[:original.index('        if input.seq <= head {')]+'''
        let mut number=[0];
        let successor=match col_boundary::col_delivery(head,input.seq,needs_strict,
            input.durability==Durability::Strict,&mut number).unwrap() {
            1=>return Ok(Prepared::Repeated(number[0])),
            2=>return Err(Refusal::Gap(number[0])),
            3=>return Err(Refusal::StrictRequired),
            4=>number[0],
            _=>crate::invariant("invalid delivery command")
        };
'''+original[original.index('        let mut writes = point::Writes::new(limit);',original.index('        if input.seq <= head {')):])
    replace(engine,'commit_store','''
        let result=self.store.commit(batch,durability);
        let code=match result {
            Ok(())=>0,Err(StoreRefusal::Busy)=>1,
            Err(StoreRefusal::HostFailure(_))=>2,Err(_)=>3,
        };
        let flags=col_boundary::col_committed(self.maintenance_owed(),
            durability==exact_store_api::Durability::Strict,code).unwrap();
        self.update(flags,false);
        if flags&4!=0 {self.lose_reply();}
        result''')
    path=p/'reclaim.rs'
    original=path.read_text()
    original=original[:original.index('        let progress = (!plan.complete)')]+Path('oracle/adapter/reclaim.inc.rs').read_text()+original[original.index('        Ok(!self.jobs.is_empty())'):]
    original=original.replace('strict: bool,','steps: u8,',1).replace('if strict { 0 } else { self.reclaim_steps + 1 }','steps')
    start=original.index('let (_, version) = split_version(&key)?;')
    path.write_text(original[:start]+'''let mut found=[0];
                match col_boundary::col_find_cut(&key,&value,generation,&mut found).unwrap() {
                    2=>Search::Found(Change{key,generation:found[0]}),
                    1=>Search::After(key),
                    _=>return Err(Refusal::DamagedStore)
                }'''+original[original.index('\n            }\n        };',start):])
    def segment(file,start,end,body):
        path=p/(file+'.rs')
        src=path.read_text()
        a=src.index(start)
        path.write_text(src[:a]+body+src[src.index(end,a):])
    segment('window/mod','let superseded = generation != active.generation;', '            .then(|| {','''let prior=active.presented.as_ref().map_or(0,|(base,_)| *base);
        let command=col_boundary::col_credit(revision,generation,active.generation,base,prior,repaired.is_some(),active.refresh).unwrap();
        if command==0 {return Ok(None)}
        let accepted=command&2!=0;
        let repair=command&4!=0;
        let superseded=command&8!=0;
        let pending=(command&16!=0)
''')
    segment('window/mod','superseded && !active.refresh,','                )','''command&32!=0,
                    command&64!=0,
''')
    segment('window/read','let nearer = |cut:', '        let mut next = boundary','''let nearer=|cut:&[u8],other:&[u8]| col_boundary::col_nearer(at,cut,other,forward).unwrap();
''')
    segment('window/origin','let short = positions.len()', '        (links.read)','''let edge=match from{Cut::Low=>0,Cut::High=>2,_=>1};
        let complete=col_boundary::col_projection(edge,reverse,positions.len() as u64,limit as u64).unwrap();
''')
    segment('window/origin','let at = [family.as_slice()', '    let mut positions','''let mut dst=vec![0;family.len()*2+cut.len()+1];
    let split=col_boundary::col_origin_bounds(&family,&cut,reverse,&mut dst).unwrap();
    let (lo,hi)=dst.split_at(split as usize);
''')
    segment('origin','if edit.collection != origin.collection.id', '        let successor = OriginHead','''let mut next=[0];
        let seq=match col_boundary::col_origin_edit(edit.collection,origin.collection.id,
            &records::encode_head(head), &records::encode_head(edit.expected_head),edit.op.epoch,edit.op.counter,
            edit.writes.len() as u64,&mut next).unwrap(){
            1=>return Err(NotOpen),
            2=>return origin.checked(Err(Damaged)),
            3=>return Err(EditSize(edit.writes.len())),
            4=>next[0],
            _=>crate::invariant("edit command")
        };
''')
    segment('pages','if !position.order.starts_with','            let old = point::gather','''if !col_boundary::col_offer(&at,&span.lo,&span.hi,position.order.starts_with(&ticket.span.prefix),
                supplied.add(point.key.clone())).unwrap() {return Err(Refusal::WrongPage)}
''')
    segment('pages','row.stamp <= capture && order == current',' {\n','col_boundary::col_omit(order,&current,row.stamp,capture).unwrap()')
    change=p/'window/change.rs'
    change.write_text(change.read_text().split('pub(super) fn diff')[0]+
        Path('oracle/adapter/packet.rs').read_text()+Path('oracle/adapter/diff.rs').read_text())
    shutil.copyfile('oracle/adapter/tickets.rs',p/'tickets.rs')
    host=root/'store/file-host/Cargo.toml'
    host.write_text(host.read_text().replace('exact-collection = {','col-boundary={path="../col-boundary"}\nexact-collection = {'))
    loc='name = "exact-store-file-host"\nversion = "0.1.0"\ndependencies = ['
    lock.write_text(lock.read_text().replace(loc,loc+'\n "col-boundary",'))
    probe=p.parent/'probe'
    rows=probe/'rows.rs'
    replace(rows,'body_size','col_boundary::col_probe_size(self as u32,id as u64).unwrap() as usize')
    replace(rows,'chunk','col_boundary::col_probe_chunk(self as u32,pages).unwrap() as usize')
    replace(rows,'edit','''let mut state=[self.number,self.body as u64,self.extra as u64];
        assert!(col_boundary::col_probe_edit(&mut state,kind as u32,id as u64).unwrap());
        self.number=state[0];
        self.body=u32::try_from(state[1]).expect("collection ABI range");
        self.extra=state[2] as usize;''')
    replace(rows,'row','''let mut body=vec![0;shape.body_size(id)+self.extra];
        assert!(col_boundary::col_probe_bytes(id as u64,self.body,0,&mut body).unwrap());
        Row{shape:1,version:1,fields:vec![text(id),Value::Unsigned(self.number),Value::Bytes(body)]}''')
    replace(rows,'text','''let mut dst=[0;20];
        let n=col_boundary::col_probe_text(id as u64,&mut dst).unwrap();
        Value::Text(String::from_utf8(dst[..n as usize].to_vec()).unwrap())''')
    replace(rows,'span','''let mask=col_boundary::col_probe_cuts(ids.start as u64,ids.end as u64,rows as u64).unwrap();
        Span{prefix:vec![],lo:if mask&1!=0 {Cut::Low}else{Cut::Before(position(ids.start))},
             hi:if mask&2!=0 {Cut::High}else{Cut::Before(position(ids.end))}}''')
    drive=probe/'drive.rs'
    drive.write_text(drive.read_text().replace('((index * width + i) * 7_919) % rows','col_boundary::col_probe_id(index as u64,width as u64,i as u64,rows as u64).unwrap() as usize'))
    replace(drive,'token','''let mut dst=[0;8];
        let n=col_boundary::col_probe_token(cursor as u64,&mut dst).unwrap();
        dst[..n as usize].to_vec()''')
    replace(probe/'store.rs','count','''let mut words=[0;5];
        for (key,value) in batch.entries(){
            assert!(col_boundary::col_probe_given(&mut words,key,value.is_some(),value.map_or(0,|v|v.len() as u64)).unwrap());
        }
        let [puts,key_bytes,value_bytes,deletes,fields]=words;
        Self{puts,key_bytes,value_bytes,deletes,fields}''')
    replace(probe/'store.rs','ask','''let a=self.asked.get();
        let mut state=[a.gets,a.ranges,a.keys];
        assert!(col_boundary::col_probe_ask(&mut state,gets,ranges,keys).unwrap());
        let [gets,ranges,keys]=state;
        self.asked.set(Asked{gets,ranges,keys});''')
    replace(probe/'output.rs','ns','let mut ns=[0]; if !col_boundary::col_probe_ns(duration.as_secs(),duration.subsec_nanos(),&mut ns).unwrap(){panic!("called `Result::unwrap()` on an `Err` value: TryFromIntError(())")} ns[0]')
    replace(probe/'output.rs','add','''let pack=|g:Given|[g.puts,g.key_bytes,g.value_bytes,g.deletes,g.fields];
        let mut totals=pack(self.given);
        assert!(col_boundary::col_probe_totals(&mut totals,&pack(commit.given)).unwrap());
        let [puts,key_bytes,value_bytes,deletes,fields]=totals;
        self.given=Given{puts,key_bytes,value_bytes,deletes,fields};
        count_io(&mut self.io,commit.totals().1);''')
    segment('../probe/output','while first + 1 < worker.len()', '        fields.push','''let times=worker.iter().map(|t|ns(t.duration_since(origin))).collect::<Vec<_>>();
        first=col_boundary::col_probe_first(u32::try_from(first).expect("collection ABI range"),&times,ns(reply.arrival.duration_since(origin))).unwrap() as usize;
''')
    replace(spaces,'show','''let mut state=[self.space.get()];
        col_boundary::col_space_switch(&mut state,space).unwrap();
        self.space.set(state[0]);''')
    replace(spaces,'within','''let mut state=[self.space.get()];
        let saved=col_boundary::col_space_switch(&mut state,space).unwrap();
        self.space.set(state[0]);
        let value=read(self);
        self.show(saved);
        value''')
    segment('served_page/space','let skip = self.prefix.len() + 5;', '    fn commit(','''let mut logical=Vec::new();
        self.store.range(physical,&mut |key,value|{
            logical.resize(key.len().max(6),0);
            let n=col_boundary::col_logical(&self.prefix,key,&mut logical).unwrap();
            visit(&logical[..n as usize],value)
        })
    }

''')
    path=p/'storage.rs'
    initial=path.read_text()
    path.write_text(initial[:initial.index('impl PrimaryRecord {')]+Path('oracle/adapter/record_loan.rs').read_text()+Path('oracle/adapter/frame.rs').read_text()+Path('oracle/adapter/primary.rs').read_text()+initial[initial.index('/// Reads a whole row'):])
    replace(p/'served_page/checkpoint.rs','wire','''let mut bytes=Vec::new();
        for row in rows{bytes.extend(crate::storage::RecordLoan::row(row).write(true,false).map_err(|_| Refusal::WrongShape)?);}
        Ok(bytes)''')
    path.write_text(path.read_text().replace('PrimaryRecord::decode(&bytes, marker(collection))','PrimaryRecord::from_store_value(bytes, marker(collection))'))
    path.write_text(path.read_text().split('/// Reads a whole row')[0]+Path('oracle/adapter/spec.rs').read_text()+Path('oracle/adapter/storage.rs').read_text())
    replace(path,'visit_records','''let mut a=[0;1024];let mut b=[0;1024];let mut sizes=[0;2];
        let mode=col_boundary::col_record_scan(source,prefix,after.unwrap_or_default(),after.is_some(),&mut a,&mut b,&mut sizes).unwrap();
        let low=&a[..sizes[0] as usize];
        let lo=match mode {1=>Bound::Included(low),2=>Bound::Excluded(low),_=>return Err(Refusal::WrongKey)};
        let hi=Bound::Excluded(&b[..sizes[1] as usize]);
        store.range(Range{lo,hi,limit,reverse:false},&mut |key,value|visit(&key[RECORD_PREFIX_BYTES..],value)).map_err(crate::store_refusal)''')
    replace(path,'primary_key','stream_key(collection,key)')
    replace(path,'order_key','database_key(collection,Some(&position.order),&position.key,generation)')
    replace(path,'marker','''let mut stack=[0;128];
        let mut spill;
        let marks=if collection.fields.len()<=stack.len(){&mut stack[..collection.fields.len()]}else{spill=vec![0;collection.fields.len()];&mut spill[..]};
        for (out,v) in marks.iter_mut().zip(collection.fields){*out=v.apart.is_some() as u8;}
        collection.fields.get(col_boundary::col_marker(marks).unwrap() as usize).and_then(|f|f.apart.as_ref())''')
    segment('storage','/// Every field inline.', 'pub fn collection_prefix','')
    segment('storage','const MAX_RECORD_NAME:', 'pub(crate) fn named_record_key','')
    path=p/'layout.rs'
    path.write_text(path.read_text().split('pub(crate) fn prepare')[0]+Path('oracle/adapter/layout.rs').read_text())
    segment('reclaim/job','pub(crate) fn load(\n    descriptor:', '#[derive(Clone, Default, PartialEq)]','')
    segment('reclaim/job','pub(crate) type Jobs','#[derive(Clone)]',Path('oracle/adapter/job_index.rs').read_text())
    replace(job,'key','''let mut dst=vec![0;15];
        assert!(col_boundary::col_job_key(collection,generation,&mut dst).unwrap()); dst''')
    replace(job,'new','''let mut state=[0;3];assert!(col_boundary::col_job_new(displaced,&mut state).unwrap());
        Self{span,displaced:state[0],pressured:state[1]!=0,cursor:match state[2]{0=>Cursor::default(),_=>unreachable!()}}''')
    replace(job,'cut','&self.key[..col_boundary::col_change_cut(&self.key).unwrap() as usize]')
    segment('reclaim','let Some((generation, id, job)) = self','        let collection = self','''let Some((generation,id,job))=self.jobs.oldest()? else{return Ok(false)};
''')
    path=p/'reclaim.rs'
    path.write_text(path.read_text().replace('collection, generation, job))','collection, generation, &job))'))
    segment('reclaim','let jobs = self','        self.reclaim_steps =','''let raw=if complete{vec![]}else{job.encode().expect("validated job")};
        self.jobs.put(id,generation,&raw,job.pressured,complete).expect("selected job");
''')
    segment('lib','for (id, new) in jobs {','        Ok(())','self.jobs.merge(jobs);\n')
    cov.write_text(cov.read_text().replace('type OpenJobs = Map<u64, Job>;','type OpenJobs = Jobs;')
        .replace("open: Option<&'a OpenJobs>", "open: (u32,&'a OpenJobs)").replace('jobs.get(&id)','(id,jobs)')
        .replace('staged.jobs.insert(version, job);','staged.jobs.put(id,version,&job.encode()?,false,false)?;'))
    replace(cov,'into_jobs','''let mut result=Jobs::default();
        for (_,s) in self.0 {result.merge(s.jobs)}
        result''')
    segment('coverage','let covering = self.covering_job','    fn cover(\n','''let (id,open)=self.open;
        let (generation,loaded,found)=open.effective(self.staged.map(|s|&s.jobs),id,prefix,cut,before,version,cover.generation,cover.loaded);
        (Cover{generation,loaded},found)
    }

''')
    segment('window/read','let mut next = boundary.to_vec();','        let (lo, hi) = if forward','''let mut next=self.engine.jobs.near(self.collection.id,&self.keys.prefix,at,boundary,forward);
''')
    segment('origin/records','pub(super) fn catalog(', '/// What a point','')
    segment('origin','pub(crate) struct Origin', "impl<'a, S: Store> Engine",Path('oracle/adapter/origin.rs').read_text())
    segment('origin',"impl Origin<'_> {\n    pub(crate) fn checked<T>(&self, result: Result<T, OriginRefusal>) -> Result<T, OriginRefusal> {\n        if matches!",'impl<S: Store> OriginPort','')
    path=p/'origin.rs'
    t=path.read_text()
    path.write_text(t[:t.rindex('pub(crate) fn store_reason')])
    replace(path,'new_origin_selected','''let words=crate::storage::catalog(schema.collections,schema.sources);
        let mut h=vec![0;128+4*words.len()+(app_id.len()+name.len())/8];
        let mut keys=[0;21];
        let code=col_boundary::col_origin_select(&words,app_id.as_bytes(),name.as_bytes(),links.is_some(),&mut h,&mut keys).unwrap();
        if code!=0{return Err(why(code,&h,name))}
        let collection=&schema.collections[h[7] as usize];
        let mut catalog=vec![0;35+app_id.len()+name.len()+6*collection.fields.len()];
        let n=col_boundary::col_catalog(&h,app_id.as_bytes(),name.as_bytes(),&mut catalog).unwrap();
        assert_ne!(n,0);
        catalog.truncate(n as usize);
        let origin=Origin{collection,links,head_key:keys[..7].to_vec(),keys,catalog,h:RefCell::new(h)};
        Ok(Self::from_store(schema,store,Default::default(),Some(origin)))''')
    replace(path,'selected_origin','''let item=self.origin.as_ref();
        let loan=item.map(|o|o.h.borrow());
        match col_boundary::col_origin_link(loan.as_ref().map_or(&[][..],|v|v.as_slice())).unwrap(){
            1|2=>Ok(item.unwrap()),n=>Err(why(n,&[],""))
        }''')
    replace(path,'confirm_origin','''if !col_boundary::col_origin_confirm(&records::encode_head(OriginPort::head(self)?),&records::encode_head(expected)).unwrap(){return Err(OriginRefusal::Damaged)}
        self.origin_tx(3,None).map(|_|())''')
    segment('origin','let batch = origin.checked(records::stage(', '\n    }\n}', '''self.origin_tx(2,Some((edit.writes,successor))).map(|published|published.then_some(successor))''')
    replace(path,'open','''let origin=self.selected_origin()?;
        origin.gate(self.uncertain.get(),true,app_id,name)?;
        if let Some(head)=origin.recover(&self.store)?{return Ok(head)}
        self.origin_tx(1,None).map(|_|OriginHead::default())''')
    replace(path,'head','''let origin=self.selected_origin()?;
        origin.gate(self.uncertain.get(),false,"","")?;
        let bytes=self.store.get(&origin.head_key).map_err(store_reason)?;
        origin.checked(records::decode_head(bytes.as_deref()))''')
    path=p/'window/origin.rs'
    path.write_text(path.read_text().split('fn read_run(')[0].replace('    bool,\n    &[Vec<u8>],','    u32,\n    &Locators,')+Path('oracle/adapter/project.rs').read_text())
    path=p/'storage.rs'
    path.write_text(path.read_text().replace('fn invalid_status(', 'pub(crate) fn invalid_status(').replace('fn spec(c:', 'pub(crate) fn spec(c:').replace('fn values(&mut self, values:', 'pub(crate) fn values(&mut self, values:'))
    segment('origin/records','/// What a point','pub(crate) fn check_primary',Path('oracle/adapter/origin_loan.rs').read_text()+Path('oracle/adapter/stage.rs').read_text())
    path=p/'storage.rs'
    path.write_text(path.read_text().replace('9 => Invalid::Shape,','').replace('10 => Invalid::Projection,','9 => Invalid::Shape,10 => Invalid::Projection,'))
    segment('origin/records','let start = family_key(collection.id, 1, false);','    let mut checked = Ok(());','''let (tag,pos)=match from{Cut::Low=>(0,None),Cut::High=>(3,None),Cut::Before(p)=>(1,Some(p)),Cut::After(p)=>(2,Some(p))};
    let encode=|v:&[Value]|crate::storage::primary_key(collection,v).map_err(|_| Damaged);
    let (order,key)=match pos{Some(p)=>(encode(&p.order)?,encode(&p.key)?),None=>(vec![],vec![])};
    let mut a=[0;1024];let mut b=[0;1024];let mut sizes=[0;2];
    let mode=col_boundary::col_origin_range(collection.id,tag,reverse,&order,&key,&mut a,&mut b,&mut sizes).unwrap();
    let start=&a[..sizes[0] as usize];let end=&b[..sizes[1] as usize];
    let lo=if mode==2{Bound::Excluded(start)}else{Bound::Included(start)};
    let hi=if mode==3{Bound::Included(end)}else{Bound::Excluded(end)};
''')
    replace(p/'origin/records.rs','check_primary','''let mut loan=RecordLoan::default();
        loan.values(&row.identity.key);
        loan.values(&row.position.key);
        let mut h=vec![0;32+loan.meta.len()*4+loan.bytes.len()/8];
        col_boundary::col_origin_identity(row.generation,row.stamp,seq,&loan.meta,&loan.bytes,&mut h).unwrap().then_some(()).ok_or(OriginRefusal::Damaged)''')
    segment('served_page','    pub fn admit(\n        schema:', '    pub fn attach<S: Store>(self, store: S) -> Result','')
    segment('served_page','    pub fn prepare_open(self, store:', '    fn encode_head','')
    segment('served_page','    fn read_head(', '/// A checked page port','}\n')
    segment('served_page','self.admitted.resume(\n','))?;\n        self.engine','self.admitted.resume(self.store()')
    page.write_text(page.read_text().split("fn apart_fields<'a>")[0])
    segment('served_page','#[inline(never)]','/// A whole-collection',Path('oracle/adapter/paged.rs').read_text())
    page.write_text(page.read_text().replace('reclaim_owed: self.1,\n            reclaim_full: false,','reclaim:[self.1.into(),0],'))
    segment('served_page','    reclaim_owed: bool,','\n}', '    reclaim:[u32;2],')
    segment('served_page','    fn check_authority(', '    pub fn page(', '')
    segment('served_page','    pub fn read(', '    pub fn store(', '')
    segment('served_page','    /// Runs one store slice', '/// One attempt owns','}\n')
    segment('served_page','    pub fn commit(', '/// Rank and write','}\n')
    segment('served_page','let (fresh, retired) = match load', '        let engine = &self.owner.engine;', '''
        let (kind,retired)=match load{Load::First=>(1,[None;2]),Load::Reload{retired}=>(2,retired),Load::Retry=>(3,[None;2])};
        let mut words=next.words();
        for (i,v) in retired.iter().enumerate(){words[i+6]=v.map_or(1u64<<32,|v|v as u64)}
        let mut plan=[0;5];
        match k::col_page_plan(self.head,kind,&words,&mut plan).unwrap(){
            2=>return Ok(Staged::new(next,&plan,None,Marks::default())),
            3=>return Err(Refusal::Exhausted),1=>(),_=>unreachable!()
        }
        let (seq,fresh)=(plan[0],plan[1]!=0);
''')
    segment('served_page','let rank = match old.as_ref()', '            row.fields[slot]', '''
            let (tag,v)=match old.as_ref().and_then(|row|row.position.order.last()){
                Some(Value::Unsigned(v))=>(1,*v),Some(_)=>(2,0), None=>(0,0),
            };
            let mut words=next.words();
            let mut result=[0];
            match k::col_page_rank(tag,v,&mut words,&mut result).unwrap(){
                3=>return Err(Refusal::DamagedStore),4=>return Err(Refusal::Exhausted),
                1|2=>(),_=>unreachable!()
            }
            *next=Checkpoint::unpack(words,next.rows);
            let rank=result[0];
''')
    page.write_text(page.read_text().replace('receipt == Some(next.receipt())','k::col_page_receipt(receipt.as_deref().unwrap_or_default(),&next.receipt()).unwrap()')
        .replace('let space = next.target();','let space=u32::try_from(plan[2]).expect("collection ABI range");').replace('if space != 0 && next.next','if plan[3]!=0')
        .replace('retires: retired.iter().any(Option::is_some)','retires: plan[4]!=0')
        .replace('let mut seen = BTreeSet::new();','let mut seen=crate::pages::Supplied::new(rows.len());')
        .replace('!seen.insert(key.clone())','!seen.add(&key)')+Path('oracle/adapter/page_ops.rs').read_text())
    segment('served_page','struct Staged {',"impl<S: Store> ServedPage<'_, '_, S> {",Path('oracle/adapter/staged.rs').read_text())
    segment('served_page','        if space != 0 {','\n    }\n', """        let mut completed=0;
        loop {
            completed=k::col_page_post(&plan,&words,completed).unwrap();
            match completed {
                0=>break,
                1=>writes=writes.rekey(|key|space::physical(collection.id,space,key))?,
                2|3=>writes.put(space::job_key(collection.id,words[completed as usize+4].try_into().unwrap()),Vec::new())?,
                4=>writes.put(space::receipt_key(collection.id,space,next.page),next.receipt())?,
                _=>unreachable!(),
            }
        }
        Ok(Staged::new(next,&plan,Some(writes),marks))""")
    pages=p/'pages.rs'
    pages.write_text(pages.read_text().replace('let mut supplied = Set::new();','let mut supplied=Supplied::new(page.rows.len());')
        .replace('supplied.add(point.key.clone())','supplied.add(&point.key)')+Path('oracle/adapter/seen.rs').read_text())
    body=page.read_text()
    a=body.index('    if fresh {',body.index('fn write_rows('))
    start=body.index('        let span = Span {',a)
    stop=body.index('    }\n    let mut seen',start)
    end=body.index('        let position = collection.position(&row)',stop)
    page.write_text(body[:a]+'''
    let n=rows.len();
    let mut seen=crate::pages::Supplied::new(n);
    let mut counts=Counts::default();
    let mut input=rows.into_iter();
    let mut cursor=[0;2];
    loop {
        let phase=k::col_page_walk(&mut cursor,fresh,admitted.rank.is_some(),n as u64).unwrap();
        match phase {
            4=>break,
            1=>{'''+body[start:stop]+'''
                continue
            }
            2|3=>(),
            _=>unreachable!()
        }
        let mut row=input.next().unwrap();
'''+body[end:].replace('if let Some(slot) = admitted.rank {','if phase==3 {let slot=admitted.rank.unwrap();'))
    point.write_text(point.read_text().split('pub(crate) enum PutEffect')[0]+Path('oracle/adapter/point.rs').read_text())
    path=p/'storage.rs'
    path.write_text(path.read_text().replace('fn values(&self, offset:', 'pub(crate) fn values(&self, offset:').replace('fn record(&self) -> PrimaryRecord','pub(crate) fn record(&self) -> PrimaryRecord'))
    page.write_text(page.read_text().replace('collection.position(&row).map_err(position_error)?','crate::point::locate(collection,&row)?'))
    replace(point,'row_payload','''let sizes=row.fields.iter().map(|field|match field{
        Value::Bytes(v)=>v.len()as u64,Value::Text(v)=>v.len()as u64,_=>0
    }).collect::<Vec<_>>();
    self.payload(k::col_point_payload(&sizes).unwrap()as usize)''')
    replace(point,'source_records','''for edit in records{
        self.visit()?;
        let (name,v)=match *edit{RecordEdit::Put{name,value}=>(name,Some(value)),RecordEdit::Delete{name}=>(name,None)};
        let mut key=[0;1024];
        let n=k::col_point_source(source,name,v.is_some(),v.map_or(0,|v|v.len()as u64),&mut key).unwrap();
        match n{
            4=>return Err(Refusal::WrongKey),
            3=>return Err(oversize(v.unwrap().len(),MAX_BATCH_BYTES)),
            _=>()
        }
        let key=key[..n as usize].to_vec();
        match v{
            Some(v)=>{self.payload(v.len())?;self.put(key,v.to_vec())?}
            None=>self.delete(key)?
        }
    }
    Ok(())''')
    replace(point,'local_points','''let mut rows=Rows::new();
    let mut counts=Counts::default();
    let mut input=[0u32;256];
    let mut n=0;
    crate::storage::emit_spec(schema.collections,schema.sources,|word|{
        if let Some(slot)=input.get_mut(n){*slot=word}
        n+=1
    });
    let extra;
    let mut fallback;
    let mut stack=[0u64;1088];
    let (spec,h)=if n<=input.len(){(&input[..n],&mut stack[..])}else{
        extra=crate::storage::catalog(schema.collections,schema.sources);
        fallback=vec![0;64+4*n];
        (&extra[..],&mut fallback[..])
    };
    for delta in local{
        self.visit()?;
        let kind=match &delta.edit{DeltaEdit::Put(_)=>1,DeltaEdit::Remove(_)=>2,_=>3};
        let result=k::col_local_point(spec,delta.collection,kind,h).unwrap();
        let point=match (result,&delta.edit){
            (1,DeltaEdit::Put(r))=>{self.row_payload(r)?;Point::put(&schema.collections[h[5]as usize],r)?},
            (2,DeltaEdit::Remove(key))=>Point::remove(&schema.collections[h[5]as usize],key)?,
            (8,_)=>return Err(Refusal::WrongCollection),
            (9,_)=>return Err(Refusal::WrongShape),
            _=>unreachable!()
        };
        point.apply(store,jobs,0,&mut rows,self,&mut counts)?;
    }
    Ok(())''')
    path.write_text(path.read_text().replace("fn emit_spec(", "pub(crate) fn emit_spec("))
    point.write_text(point.read_text().replace('struct PutEffect(u32)','struct PutEffect(pub(crate) u32)'))
    pages.write_text(pages.read_text().split("impl<'a, S: Store>")[0].replace('Position, PutEffect)>,','Position)>,\n    effects: Vec<u32>,')+Path('oracle/adapter/seen.rs').read_text()+Path('oracle/adapter/batch.rs').read_text())
    cov.write_text(cov.read_text().split("fn prefix_key(")[0]+Path('oracle/adapter/marks.rs').read_text())
    replace(cov,'from_cuts','projection(collection,prefix,&[cuts.0,cuts.1],None)')
    replace(cov,'state','match k::col_mark_loaded(self.loaded).unwrap(){1=>Coverage::Loaded,_=>Coverage::Hole}')
    job.write_text(job.read_text().replace('fn decode(input:', 'pub(super) fn decode(input:'))
    segment('reclaim','struct Slice {','fn deletions(',Path('oracle/adapter/reap.rs').read_text())
    segment('reclaim','if self.uncertain.get()', '        let plan = self.fence', '''match k::col_reap_gate(self.uncertain.get(),self.origin.is_some(),&[],0).unwrap(){
            1=>return Err(Refusal::LostAuthority),
            2=>return Err(Refusal::WrongCollection),
            _=>()
        }
        let Some((generation,id,job))=self.jobs.oldest()? else{return Ok(false)};
        let ids:Vec<_>=self.schema.collections.iter().map(|c|c.id).collect();
        let collection=match k::col_reap_gate(false,false,&ids,id).unwrap(){
            3=>return Err(Refusal::DamagedStore),
            i=>&self.schema.collections[i as usize-4],
        };
''')
    replace(change,'end','if k::col_notice_end(grant.is_some(),grant.unwrap_or_default(),self.grant).unwrap(){self.lease=None}')
    segment('window/change','impl ViewObserver', 'pub(super) struct Point',Path('oracle/adapter/notice.rs').read_text())
    segment('window/change','impl Body {','fn packet(', '')
    cov.write_text(cov.read_text().replace('fn projection(', 'pub(crate) fn projection('))
    mod=p/'window/mod.rs'
    shutil.copyfile('oracle/adapter/view_index.rs',mod.parent/'view_index.rs')
    mod.write_text(mod.read_text().replace('mod change;', 'mod change;\nmod view_index;').replace('Map<Vec<u8>, change::Point>', 'view_index::Index<change::Point>').replace('points: Map::new()', 'points: view_index::Index::new()'))
    run=p/'window/run.rs'
    run.write_text(run.read_text().replace('Map<Vec<u8>, Arc<Held>>', 'super::view_index::Index<Arc<Held>>').replace('Map<Vec<u8>, Vec<u8>>','super::view_index::Index<Vec<u8>>'))
    mod.write_text(mod.read_text().split('struct Lease {')[0].replace('    serial: u64,\n    grant: u64,','    session: [u64;3],')+Path('oracle/adapter/lease.rs').read_text())
    mod.write_text(mod.read_text().replace('Option<Box<dyn ViewObserver>>','Option<Box<Lease>>'))
    replace(mod,'active_mut','self.lease.as_deref_mut().expect("active lease")')
    replace(change,'end','if k::col_lease_close(&mut self.session,grant.unwrap_or_default(),grant.is_some()).unwrap(){self.lease=None}')
    replace(change,'invalidate','if k::col_lease_note(&mut self.h,3,0).unwrap(){self.points.clear()}')
    change.write_text(change.read_text().replace('self.refresh = true;', 'k::col_lease_note(&mut self.h,2,0).unwrap();').replace('self.coverage,','self.h[10]!=0,').replace('self.head = Some(seq);','k::col_lease_note(&mut self.h,1,seq).unwrap();').replace('let mut count = [self.point_bytes as u64];','').replace('&mut count,','&mut self.h[13..14],').replace('self.point_bytes = count[0] as usize;',''))
    run.write_text(run.read_text().replace('!lease.coverage','lease.h[10]==0'))
    change.write_text(change.read_text().replace('fn starts(', 'pub(super) fn starts('))
    reader=p/'window/read.rs'
    reader.write_text(reader.read_text().replace('cut_family: Vec<u8>,', 'cut_family: Vec<u8>, info: Vec<u32>,').split("impl<'a, 'schema, S: Store>")[0]+Path('oracle/adapter/reader.rs').read_text())
    segment('window/run','impl Held {','/// A settled answer', '')
    segment('window/run','impl View {','fn trim(',Path('oracle/adapter/run.rs').read_text())
    path=p/'served_page.rs'
    path.write_text(path.read_text().replace('fn descriptor_error(h:', 'pub(crate) fn descriptor_error(h:'))
    controller=Path('oracle/adapter/engine.rs').read_text().split('// body ')
    pieces=dict(body.split('\n',1) for body in controller[1:])
    segment('lib','let mut writes = point::Writes::new(limit);','        let batch = writes.finish(staged.has_hole)?',pieces.pop('stage'))
    segment('lib','let [head, state] = records.try_into()', '\n    }',pieces.pop('resume_value'))
    segment('lib','    fn retire_partition(', '    /// Reads the committed head','')
    for name,body in pieces.items():
        replace(engine,name,body)
    text=engine.read_text()
    def sub(old,new,count=1):
        nonlocal text
        assert text.count(old)==count,(old,text.count(old))
        text=text.replace(old,new)
    sub("    schema: &'a Descriptor<'a>,\n    store: S,", "    schema: &'a Descriptor<'a>,\n    catalog: Vec<u64>,\n    store: S,")
    sub('schema.validate()?;', 'admit_schema(schema,false)?;')
    sub('schema.validate_with_local_collections()?;', 'admit_schema(schema,true)?;')
    sub('if ticket.source != self.source {\n            return Err(Refusal::WrongSource);\n        }','gate(false,false,0,false,Some(self.source),ticket.source)?;')
    sub('if bound.is_some_and(|bound| bound != source) {\n            return Err(Refusal::WrongSource);\n        }','gate(false,false,0,false,bound,source)?;')
    sub('if self.engine.uncertain.get() {\n            return Err(Refusal::LostAuthority);\n        }','gate(self.engine.uncertain.get(),false,0,false,None,0)?;')
    sub('''if self.origin.is_some() {
            return Err(Refusal::WrongCollection);
        }
        if self.uncertain.get() {
            return Err(Refusal::LostAuthority);
        }
        let collection = self
            .schema
            .collection(collection)
            .map_err(|_| Refusal::WrongCollection)?;''','let collection=self.flat_read(collection)?;',2)
    sub('''if self.uncertain.get() {
            return Err(Refusal::LostAuthority);
        }
        if local.is_empty() {
            return Ok(());
        }
        if self.origin.is_some() {
            return Err(Refusal::WrongCollection);
        }''','if !gate(self.uncertain.get(),self.origin.is_some(),2,local.is_empty(),None,0)?{return Ok(())}')
    sub('if self.uncertain.get() {\n            return Err(Refusal::LostAuthority);\n        }','gate(self.uncertain.get(),false,0,false,None,0)?;',2)
    sub('''if batch.entries().next().is_none() {
            return Ok(());
        }
        self.commit(&batch, exact_store_api::Durability::Strict)''','''let empty=batch.entries().next().is_none();match k::col_engine_publish(2,0,true,empty).unwrap(){
            0=>Ok(()), a=>self.commit(&batch,store_mode(a))
        }''')
    sub('    maintenance_owed: bool,\n    durable: bool,\n    uncertain: Cell<bool>,','    flags: Cell<u32>,')
    sub('    grant: u64,\n    source: SourceId,\n}', '    handle: [u64;3],\n}')
    sub("    engine: &'engine mut Engine<'schema, S>,\n    grant: u64,", "    engine: &'engine mut Engine<'schema, S>,\n    handle: [u64;3],")
    boundary=text.index('trait ViewObserver')
    text=text[:boundary].replace('self.grant','self.handle[0]').replace('self.source','self.handle[1] as u32')+text[boundary:]
    sub('exact_store_api::Durability::Strict,\n            marks.into_jobs(),','store_mode(k::col_engine_publish(1,0,false,false).unwrap()),\n            marks.into_jobs(),')
    sub('self.view_notice(ViewNotice::Mark(collection, span));','if k::col_engine_publish(1,3,false,false).unwrap()==6{self.view_notice(ViewNotice::Mark(collection,span));}')
    engine.write_text(text+controller[0])
    replace(engine,'maintenance_owed','self.flags.get()&2!=0')
    for mode,name in enumerate(('source_grant','source_grant_for','source_read_grant')):
        ty='SourceGrant' if mode else 'PartitionGrant'
        source='source' if mode else '0'
        replace(engine,name,f"""let mut handle=[0;3];
        assert!(k::col_grant({mode},grant,{source},&mut handle).unwrap());
        {ty}{{engine:self,handle}}""")
    replace(engine,'apply_prepared',Path('oracle/adapter/answer.rs').read_text())
    for module in (engine,p/'origin.rs',p/'reclaim.rs',p/'window/mod.rs',p/'served_page.rs'):
        module.write_text(module.read_text().replace('.uncertain.get()', '.uncertain()'))
    segment('../probe/rows','const fn field(', '/// Whether the body', Path('oracle/adapter/probe_rows.rs').read_text())
    replace(rows,'schema','project_schema(self as usize)')
    for i,(ty,items,why) in enumerate([
        ('Layout',['Inline','Apart'],'use layout inline or apart'),
        ('Shape',['Small','Large','Mixed'],'use shape small, large or mixed'),
        ('Edit',['Field','Body','Resize','Same'],'use edit field, body, resize or same')]):
        src=rows.read_text()
        start=src.index('    pub fn name(',src.index('impl '+ty+' {'))
        a=src.index('{',start)+1
        b=src.index('\n    }',a)
        src=src[:a]+f'name({i},self as u32)'+src[b:]
        a=src.index('{',src.index('fn from_str(',src.index('impl FromStr for '+ty)))+1
        b=src.index('\n    }',a)
        arms=','.join(f'{j}=>Ok(Self::{v})' for j,v in enumerate(items))
        rows.write_text(src[:a]+f'match k::col_probe_parse({i},word.as_bytes()).unwrap(){{{arms},_=>Err("{why}")}}'+src[b:])
    replace(rows,'demand','''let mut h=[0;3];let mut dst=[0;20];
        let n=k::col_probe_demand(first as u64,width as u64,&mut h,&mut dst).unwrap();assert_ne!(n,0);
        let key=vec![Value::Text(String::from_utf8(dst[..n as usize].to_vec()).unwrap())];
        Demand{collection:h[0],prefix:vec![],anchor:Anchor::At(Located{identity:Identity{collection:h[0],key:key.clone()},position:Position{order:key.clone(),key}}),before:h[1],after:h[2],velocity_rows_per_second:0.}''')
    replace(probe/'store.rs','name','crate::rows::name(3,self as u32)')
    path=probe/'store.rs'
    code=Path('oracle/adapter/probe_store.rs').read_text().split('// body ')
    path.write_text(path.read_text().replace('measured: Cell<bool>','trace: Cell<[u32;3]>').replace('measured: Cell::default()','trace: Cell::default()')+code[0])
    for block in code[1:]:
        replace(path,*block.split('\n',1))
    path=probe/'output.rs'
    path.write_text(path.read_text().replace('use crate::{workload::count_io, FileIo};','use crate::FileIo;\nfn count_io(total:&mut FileIo,item:FileIo){crate::store::sum(total,item,true,false)}'))
    src=path.read_text()
    path.write_text(src[:src.index('impl Label {')]+src[src.index('#[derive(Default)]'):src.index("struct BatchFields")]+src[src.index('pub(super) fn ns'):src.index('pub(super) fn event')]+Path('oracle/adapter/probe_output.rs').read_text())
    rows.write_text(rows.read_text()+'''
impl Version{
    pub(super) fn project(v:[u64;3])->Self{
        Self{number:v[0],body:u32::try_from(v[1]).expect("collection ABI range"),extra:v[2]as usize}
    }
}
''')
    program=Path('oracle/adapter/probe_drive.rs').read_text().split('// body ')
    bodies=dict(b.split('\n',1) for b in program[1:])
    drive.write_text(drive.read_text().replace('workload::{self, count_io},',''))
    segment('../probe/drive','struct History {','fn measured<',program[0])
    segment('../probe/drive','let arrival = if period.is_zero()','        let started = Instant::now();',bodies.pop('wait'))
    for name,body in bodies.items():
        replace(drive,name,body)
    segment('../probe/drive','let ids = first..label.rows.min','    let rows = ids.len();','''let mut h=[0;4];
        assert_eq!(k::col_probe_read(u32::try_from(label.rows).expect("collection ABI range"),6,&mut h).unwrap(),4);
        let ids=first..h[3]as usize;
''')
    segment('../probe/drive','label.line(\n        out,\n        "hole",','    let mut totals = Totals::default();','''let fields=render(25,&[hole_ns,rows as u64],&[&hole.given.to_string(),&Traffic(io).to_string(),&asked.to_string()]);
    label.line(out,"hole",format_args!("{fields}"))?;
''')
    segment('../probe/drive','label.line(\n        out,\n        "reclaim",','\n}', '''let fields=render(26,&[ns,rows as u64,slices],&[&totals.given.to_string(),&Traffic(totals.io).to_string(),&asked.to_string()]);
    label.line(out,"reclaim",format_args!("{fields}"))''')
    segment('../probe/drive','if seq.is_multiple_of(10) {','        [DeltaEdit::Replace', 'durability(k::col_probe_strict(seq).unwrap()),\n')
    segment('../probe/drive','let chunk = label.shape.chunk(true);','        let elapsed = page_started.elapsed();','''let mut h=[0;5];
    let started=Instant::now();
    while k::col_probe_fill(&mut h,u32::try_from(label.rows).expect("collection ABI range"),label.shape as u32,true).unwrap()==3{
        let(first,end)=(h[1]as usize,h[2]as usize);
        let page_started=Instant::now();
        let commit=page(&mut engine,label.shape,first..end,label.rows,h[0]);
''')
    segment('../probe/drive','assert_eq!(resumed.head,','        let row = engine.lookup','''let mut keys=[0;3];
    assert!(k::col_probe_reopen(resumed.head,pages.len()as u64,u32::try_from(label.rows).expect("collection ABI range"),&resumed.tokens,&mut keys).unwrap());
    for id in keys.map(|k|k as usize){
''')
    segment('../probe/drive','let batch = index + 1;','    output::calls(label, out, "first-sync-barrier"','''let mut pair=[0;2];
        assert!(k::col_probe_call(0,index as u64,&mut pair).unwrap());
        let batch=pair[0];
        let fields=render(27,&[batch,*rows as u64,output::ns(*time)],&[&commit.given.to_string(),&Traffic(commit.totals().1).to_string()]);
        label.line(out,"first-sync-page",format_args!("{fields}"))?;
        output::calls(label,out,"first-sync-service",batch as usize,started,0,commit)?;
        let fields=render(28,&[batch],&[&output::event(started,background)]);
        label.line(out,"first-sync-between-service",format_args!("{fields}"))?;
    }
''')
    segment('../probe/drive','label.line(\n        out,\n        "first-sync-summary",','\n}', '''let fields=render(29,&[pages.len()as u64,ns],&[&totals.given.to_string(),&Traffic(totals.io).to_string()]);
    label.line(out,"first-sync-summary",format_args!("{fields}"))''')
    segment('../probe/drive','    let mut slices = 0;', '    let ns = output::ns(started.elapsed());', '''    let mut completed=[0;2];
    let started=Instant::now();
    loop {
        engine.store().measure();
        let more=engine.reclaim().unwrap();
        totals.add(&engine.store().take_commit().expect("a slice commits"));
        assert!(k::col_probe_drain(&mut completed,0).unwrap());
        if k::col_probe_prepare(5,more).unwrap()==6 { break }
    }
    let slices=completed[0];
''')
    drive.write_text(drive.read_text()
        .replace('assert_eq!(ticket.captured_seq, seq - 1);','assert!(k::col_probe_capture(seq,ticket.captured_seq).unwrap());')
        .replace('assert_eq!((ack.seq, ack.counts.inserted as usize), (seq, size));','assert!(k::col_probe_check(0,u32::try_from(size).expect("collection ABI range"),ack.counts.inserted,0,seq,ack.seq).unwrap());')
        .replace('if args == ["--help"] {','if !k::col_probe_launch(u32::try_from(args.len()).expect("collection ABI range"),args.first().map_or(&[][..],|s|s.as_bytes())).unwrap(){')
        .replace('output::ns(started.elapsed() + (started - arrival))','k::col_probe_elapsed(output::ns(arrival-origin),output::ns(origin.elapsed())).unwrap()'))
