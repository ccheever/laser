// The two structs and their derived Eq come from the pinned file.rs.
use std::path::PathBuf;
use super::bytes;
include!("walk_types.rs");

pub fn emit() {
    for (i, (a,b,target,device,index)) in [
        ("/a","b/c","b/c",1,2), ("/a","b/c","b//./c/",1,2),
        ("/a","./b","b",1,2), ("/a","b","B",1,2), ("/a","b","b",9,2),
        ("/a","b","b",1,9), ("/b","b","b",1,2), ("/a","b","bb",1,2),
        ("/a","/","//",1,2), ("/a","/","./",1,2), ("/a/cc","x","x",1,2),
        ("/a","b/../c","c",1,2), ("/a","a/.b","a/b",1,2),
    ].into_iter().enumerate() {
        let make=|p:&str,t:&str,device,index|SymlinkTraversal {
            links: vec![(p.into(),t.into(),FileIdentity{device,index})],detours:vec![]
        };
        let same=make("/a",b,1,2)==make(a,target,device,index);
        println!("pub fn test_sec_trail_{i}() -> bool:\n\tfacets no_gc, fuel
	var t: SecTrail=SecTrail()
	if t.note_hop(path: b\"/a\",target: {},device: 1,index: 2,link: true,replay: false)!=0: return false
	if t.note_hop(path: {},target: {},device: {device},index: {index},link: true,replay: true)!=0: return false
	return t.trace_same()=={}",bytes(b),bytes(a),bytes(target),u8::from(same));
    }
}
