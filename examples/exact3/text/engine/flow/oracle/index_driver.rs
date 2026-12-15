// Every byte of every threshold case runs here, including interior
// bytes for the multibyte compact representation.
#[allow(dead_code, unused_imports)]
mod k {
    include!(concat!(env!("TMPDIR"), "/abi/flow.rs"));
}
fn word(bytes: &mut &[u8]) -> u32 {
    let (a,b)=bytes.split_at(4);
    *bytes=b;
    u32::from_le_bytes(a.try_into().unwrap())
}
fn main() {
    let data=std::fs::read("indices.bin").unwrap();
    let mut records=&data[..];
    let mut checks=0;
    while !records.is_empty() {
        let size=word(&mut records) as usize;
        let (mut row,rest)=records.split_at(size);
        records=rest;
        let n=word(&mut row) as usize;
        let count=word(&mut row);
        let (text,cells)=row.split_at(n);
        let mut expected=&cells[8*count as usize..];
        let mut table=vec![0;n];
        let used=k::te_flow_finish_indices(text,count,&mut table).unwrap();
        table.truncate(used.try_into().unwrap());
        for i in 0..n+2 {
            assert_eq!(k::te_flow_index(text,count,i as u32,&table).unwrap(),word(&mut expected));
            checks+=1;
        }
        assert!(expected.is_empty());
    }
    println!("{checks}");
}
