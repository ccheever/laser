use super::bytes;

// Same marker construction as file/oauth.rs, including the raw OS path.
pub fn emit() {
    for (i,(device,index,parent,file,path)) in [
        (0,0,0,0,&b"/"[..]),
        (1,2,3,4,b"/a/b"),
        (u64::MAX,1,52,u64::MAX,b"/a/\xff"),
        (100,200,300,400,"/東京".as_bytes()),
    ].into_iter().enumerate() {
        let header=format!("2 {device} {index} {parent} {file}\n");
        let mut binding=header.as_bytes().to_owned();
        binding.extend_from_slice(path);
        println!("pub fn test_sec_held_{i}() -> bool:\n\tfacets no_gc, fuel
	var t: SecHeld=SecHeld()
	if t.retain(header: {},path: {})!=0: return false
	var buf: FixedArray[u8,{}]=fixed_new()
	return t.held_marker(edit dst: buf.as_mut_slice())=={} and gr_eq(a: buf.as_slice(),b: {})",
            bytes(header),bytes(path),binding.len(),binding.len(),bytes(binding));
    }
}
