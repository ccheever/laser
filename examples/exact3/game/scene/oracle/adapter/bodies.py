dependents=["exact-game-scene-text"]
replace_body("spawn","fn is_path(", "crate::laser_lane::gs_is_path(text.as_bytes()).unwrap()")
replace_body("spawn","fn continued(", "crate::laser_lane::gs_continued(hash, bytes).unwrap()")
replace_body("keys","fn words(","[crate::laser_lane::gs_roll_kind().unwrap(),self.0]")
replace_body("keys","pub fn keyed(","self.key(Key(crate::laser_lane::gs_keyed(path.as_bytes()).unwrap()))")
replace_body("tables","fn distance(","""
let mut row=vec![0;b.len()+1];
crate::laser_lane::gs_distance(a,b,&mut row).unwrap() as usize""")
replace_body("lib","pub(crate) fn find(","""
let probe=crate::laser_lane::gs_search(&self.bundle.tables[t].keys,key,self.seeded(Seed::KeysScanned)).unwrap();
self.count(|w|w.compared+=probe.compared);
(probe.index!=u32::MAX).then_some(probe.index as usize)""")
replace_body("resolve","fn node_of_rows(","""
let mut rows=vec![0;part.rows.len()];
let parents:Vec<_>=part.nodes.iter().map(|v|v.parent).collect();
let first:Vec<_>=part.nodes.iter().map(|v|v.first).collect();
let count:Vec<_>=part.nodes.iter().map(|v|v.count as u32).collect();
let paths:Vec<_>=part.paths.iter().map(|v|v.node).collect();
match crate::laser_lane::gs_node_rows(&parents,&first,&count,&paths,part.prefab,&mut rows).unwrap(){
0=>Ok(rows),
1=>Err(no::malformed("nodes in creation order, with their rows in order")),
2=>Err(no::malformed("every row a node's, key paths by node")),
_=>Err(no::malformed("a prefab of one root at node zero, unkeyed")),
}""")
path=src/"resolve.rs"
s=path.read_text()
a=s.index("        let ordered = table.at")
b=s.index("            return Err(no::malformed",a)
s=s[:a]+"""        let mut seen=vec![0;n];
        if !crate::laser_lane::gs_table_order(&table.keys,&table.at,&table.order,table.rows.len() as u32,&mut seen).unwrap() {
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
let capacity=6*(self.state.count as usize+ids.len());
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
