dependents=["exact-game-scene-text"]
# Preserve Reader prefix semantics. The owned Data derive still decodes
# the individual fields after K has admitted the full remaining byte count.
lib=src/"lib.rs"
before=lib.read_text()
assert before.count("if r.rest().len() > HELD {")==1
lib.write_text(before.replace("if r.rest().len() > HELD {",
    'if !crate::laser_lane::gs_content_fits(u64::try_from(r.rest().len()).expect("reader length")).unwrap() {'))
replace_body("spawn","fn is_path(", "crate::laser_lane::gs_is_path(text.as_bytes()).unwrap()")
replace_body("spawn","fn continued(", "crate::laser_lane::gs_continued(hash, bytes).unwrap()")
replace_body("keys","fn words(","[crate::laser_lane::gs_roll_kind().unwrap(),self.0]")
replace_body("keys","pub fn keyed(","self.key(Key(crate::laser_lane::gs_keyed(path.as_bytes()).unwrap()))")
# K's nearest search already calls gs_distance. No direct Rust caller remains.
table=src/"tables.rs"
text=table.read_text()
table.write_text(text[:text.index("/// The edit distance between two byte strings")])
replace_body("lib","pub(crate) fn find(","""
let probe=crate::laser_lane::gs_search(&self.bundle.tables[t].keys,key,self.seeded(Seed::KeysScanned)).unwrap();
self.count(|w|w.compared+=probe.compared);
(probe.index!=u32::MAX).then_some(probe.index as usize)""")
path=src/"resolve.rs"
s=path.read_text()
a=s.index("fn node_of_rows(")
b=s.index("/// Whether a value of",a)
s=s[:a]+(here/"oracle/adapter/layout.rs").read_text()+"\n"+s[b:]
s=s.replace("let nodes = node_of_rows(part)?;","let (plan, order) = layout(part)?;")
a=s.index("        let mut next = 0;",s.index("    fn part("))
b=s.index("            let carried =",a)
s=s[:a]+"""        let next = plan.last().map_or(0,|row|row.end as usize);
        for (r, row) in part.rows.iter().enumerate() {
            let node = plan[r].node;
            let first = plan[r].begin as usize;
            let end = plan[r].end as usize;
            let holes = &part.holes[first..end];
"""+s[b:]
a=s.index("            let mut paths: Vec<Hole>")
b=s.index("            let (mut placed,",a)
s=s[:a]+"""            let paths: Vec<Hole> = order[first..end].iter().map(|h|
                (&holes[h.ordinal as usize].path[..],h.ordinal)).collect();
"""+s[b:]
s=s.replace("table.rows.len() as u32",'u32::try_from(table.rows.len()).expect("table exceeds u32")')
a=s.index("        let ordered = table.at")
b=s.index("            return Err(no::malformed",a)
s=s[:a]+"""        let mut seen=vec![0;n];
        if !crate::laser_lane::gs_table_order(&table.keys,&table.at,&table.order,u32::try_from(table.rows.len()).expect("length exceeds the target format"),&mut seen).unwrap() {
"""+s[b:]
a=s.index("    if bundle.format !=")
b=s.index("    let mut types",a)
s=s[:a]+"""    match crate::laser_lane::gs_header(bundle.format,bundle.hz,reg.tick_rate()).unwrap(){
        700=>return Err(no::format(bundle.format,FORMAT)),
        701=>return Err(no::rate(bundle.hz,reg.tick_rate())),
        _=>{}
    }
"""+s[b:]
path.write_text(s)
p=src/"keys.rs"
s=p.read_text()
a=s.index("    entities: KeyMap")
b=s.index("    since: Option",a)
s=s[:a]+"""    state: crate::laser_lane::GsIndex,
    forward: Vec<u64>,
    reverse: Vec<u64>,
"""+s[b:]
s=s[:s.index("    fn insert(")]+s[s.index("    /// Brings the index"):]
s=s.replace("self.entities.contains_key(id)","crate::laser_lane::gs_key(&self.state,&self.forward,id).unwrap().found")
s=s.replace("self.index.entities.len()","self.index.state.count as usize")
s=s.replace("self.index.entities.is_empty()","self.index.state.count==0")
s=s.replace("self.index.entities.get(key.0).copied()", """let e=crate::laser_lane::gs_key(&self.index.state,&self.index.forward,key.0).unwrap();
        e.found.then_some(Entity{index:e.index,generation:e.generation})""")
p.write_text(s)
replace_body("keys","fn refresh(","""
use crate::laser_lane as k;
let marks=engine::marks(w,key);
let now=marks.revision();
let rebuild=k::gs_rebuild(self.since.is_some(),self.seeded(SpawnSeed::RebuildEveryLookup)).unwrap();
let (mut marked,mut ids,mut keys)=(Vec::new(),Vec::new(),Vec::new());
let mut push=|e:Entity,v:u64|{
    ids.push(u64::from(e.index)|(u64::from(e.generation)<<32));
    keys.push(v);
};
if rebuild {
    w.query::<&Key>().for_each_entity(|e,k|push(e,k.0));
}else{
    let since=self.since.unwrap();
    marked.extend(marks.marked::<Key>(since));
    for e in marks.changed::<Key>(since){push(e,w.require::<Key>(e).0);}
}
let capacity=(self.state.count as usize).checked_add(ids.len()).and_then(|n| n.checked_mul(6)).expect("directory capacity overflow");
u32::try_from(capacity).expect("directory exceeds the K slice limit");
if capacity>self.forward.len(){
    self.forward.resize(capacity,0);
    self.reverse.resize(capacity,0);
}
let next=k::gs_refresh(&self.state,&mut self.forward,&mut self.reverse,rebuild,&marked,&ids,&keys).unwrap();
assert_eq!(next.status,0);
self.count(|work|{
    work.visited+=next.visited-self.state.visited;
    work.inserts+=next.inserts-self.state.inserts;
    work.rebuilds+=next.rebuilds-self.state.rebuilds;
});
self.state=next;
self.since=Some(now);
""")
replace_body("resolve","fn sorted(","""
if crate::laser_lane::gs_sorted(&ids.collect::<Vec<_>>()).unwrap(){Ok(())}
else {Err(no::malformed(what))}""")
replace_body("lib","pub fn assemble(","""
let literal=self.literal(part,row);
let holes=self.resolved.parts[part].holes.as_flattened();
let (mut cursor,mut last)=(u32::MAX,0);
loop {
    let step=crate::laser_lane::gs_fill(holes,u32::try_from(row).expect("row exceeds u32"),u32::try_from(literal.len()).expect("length exceeds the target format"),cursor,last).unwrap();
    assert_eq!(step.status,0);
    to.raw(&literal[step.begin as usize..step.end as usize]);
    if step.hole==u32::MAX {break;}
    fill(self.bundle.parts[part].holes[step.hole as usize].source,to);
    cursor=step.next; last=step.end;
}""")
replace_body("tables","fn nearest(","""
let (t,texts)=(self.scenes.table(row)?,self.scenes.resolved.texts.get()?);
let mut labels=vec![];
let mut ends=vec![];
for text in texts {labels.extend_from_slice(text.as_bytes());ends.push(u32::try_from(labels.len()).expect("length exceeds the target format"));}
let mut scratch=vec![0;key.len()+1];
let i=crate::laser_lane::gs_nearest(&self.scenes.bundle().tables[t].keys,&labels,&ends,key.as_bytes(),&mut scratch).unwrap();
texts.get(i as usize).map(String::as_str)""")
p=src/"keys.rs"
s=p.read_text().replace("    state: crate::laser_lane::GsIndex","    pub(crate) state: crate::laser_lane::GsIndex").replace("    forward: Vec<u64>","    pub(crate) forward: Vec<u64>")
p.write_text(s)
p=src/"spawn.rs"
s=p.read_text()
a=s.index("    let mut ids: Vec<u64>")
b=s.index("    // The parameters, encoded",a)
p.write_text(s[:a]+"""
    let mut pairs:Vec<_>=keys.iter().flat_map(|&(i,k)|[k,i as u64]).collect();
    let mut work=vec![0;pairs.len()];
    let conflict=crate::laser_lane::gs_conflict(&index.state,&index.forward,&mut pairs,&mut work).unwrap();
    if conflict.status==713 {return refused(no::spawn_key_used(id,conflict.key));}
    assert_eq!(conflict.status,0);
    let n=crate::laser_lane::gs_spawn_count(u32::try_from(part.nodes.len()).expect("length exceeds the target format"),seeded(SpawnSeed::HalfSpawned)).unwrap();
    let reversed=seeded(SpawnSeed::NodesReversed);
    let ordinal=|node:usize|crate::laser_lane::gs_ordinal(u32::try_from(node).expect("node exceeds u32"),n,reversed).unwrap();
"""+s[b:])
# Preserve the original typed Fragment at the boundary, replacing format!.
p=src/"refusal.rs"
s=p.read_text()
line='Fragment::new(format!($message), $code, vec![$($arg.into()),*])'
assert s.count(line)==1
p.write_text(s.replace(line,'render($code,vec![$($arg.into()),*])')+"""
fn render(code:&'static str,args:Vec<exact_game_core::data::refusal::Argument>)->Fragment {
    use exact_game_core::data::refusal::Argument;
    let mut payload=Vec::new();
    let mut fields=Vec::with_capacity(args.len());
    for arg in &args {
        let mut span=|value:&str|{
            let at=u64::from(u32::try_from(payload.len()).expect("payload offset exceeds u32"));
            payload.extend_from_slice(value.as_bytes());
            at|((u64::from(u32::try_from(value.len()).expect("text exceeds u32")))<<32)
        };
        fields.push(match arg{
            Argument::Unsigned(v)=>*v,
            Argument::Text(v)=>span(v),
            Argument::Owned(v)=>span(v),
            _=>unreachable!(),
        });
    }
    let mut out=vec![0;payload.len()+512];
    let n=crate::laser_lane::gs_sentence(code[1..].parse().unwrap(),&fields,&payload,&mut out).unwrap();
    assert!(n as usize<=out.len());
    out.truncate(n as usize);
    Fragment::new(String::from_utf8(out).unwrap(),code,args)
}
""")

# Decode through K, then copy only validated spans into the retained OnceLock.
p=src/"tables.rs"
s=p.read_text()
a=s.index("        let Ok(KeyTexts")
b=s.index("        let ours =",a)
s=s[:a]+"""        if crate::laser_lane::gs_names(texts,0,false,false).unwrap()!=0 {return false;}
"""+s[b:]
s=s.replace("        if checked && digest != ours {","""        let status=crate::laser_lane::gs_names(texts,ours,checked,self.resolved.texts.get().is_some()).unwrap();
        if status==2 {""")
s=s.replace("        self.resolved.texts.set(texts).is_ok()","""        if status!=0 {return false;}
        let mut labels=Vec::new();
        let mut cursor=0;
        while (cursor as usize)<texts.len() {
            let label=crate::laser_lane::gs_label(texts,cursor).unwrap();
            if label.end==u32::MAX {break;}
            labels.push(String::from_utf8(texts[label.begin as usize..label.end as usize].to_vec()).unwrap());
            cursor=label.end;
        }
        self.resolved.texts.set(labels).is_ok()""")
p.write_text(s)
