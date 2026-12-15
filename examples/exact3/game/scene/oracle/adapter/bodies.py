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
