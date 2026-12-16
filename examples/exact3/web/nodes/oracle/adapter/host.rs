mod plan_view;
extern crate webnodes_k;
mod nodes_adapter {
    use super::webnodes_k::ffi;
    use std::sync::OnceLock;

    pub fn called(name: &str) {
        use std::io::Write;
        if let Some(path) = std::env::var_os("NODES_TRACE") {
            let mut file = std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap();
            file.write_all(format!("{name}\n").as_bytes()).unwrap();
        }
    }
    pub fn detail(name:&str){
        if std::env::var_os("NODES_DETAIL").is_some(){called(name)}
    }
    pub fn bytes(size: usize, f: impl FnOnce(&mut [u8])->Result<i64,ffi::LaserError>) -> String {
        let mut buf=vec![0;size];
        let n=usize::try_from(f(&mut buf).unwrap()).unwrap();
        assert!(n<=buf.len());
        buf.truncate(n);
        String::from_utf8(buf).unwrap()
    }
    // Rust borrows &'static str from the schema. Materialize each K row once
    // on first demand and retain it for the lifetime of this test executable.
    pub struct Row {
        pub tags: [u8;3],
        pub name: String,
        pub svg: String,
    }
    pub fn row(group: usize, index: u32) -> &'static Row {
        static CELLS: [[OnceLock<Row>; 512]; 3] = [const { [const {OnceLock::new()};512] };3];
        CELLS[group][index as usize].get_or_init(|| {
            let get = [ffi::web_nodes_emit,ffi::web_nodes_control,ffi::web_nodes_prop][group];
            called(["node","control","prop"][group]);
            let mut tags=[0;3];
            assert_eq!(get(index,3,&mut tags).unwrap(),3);
            Row {tags, name:bytes(512,|b|get(index,0,b)),svg:bytes(512,|b|get(index,1,b))}
        })
    }
}
