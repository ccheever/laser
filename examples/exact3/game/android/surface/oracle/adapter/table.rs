include!(env!("TINY_ABI"));
include!("../registry.rs");
fn main() {
    let mut rows=Vec::new();
    for i in 0.. {
        let g=ffi::gas_game(i).unwrap();
        if g.factory==0 {break;}
        let mut name=[0;8];
        let len=ffi::gas_name(i,&mut name).unwrap();
        rows.push((String::from_utf8(name[..len as usize].to_vec()).unwrap(),g.factory,g.digest,g.assets));
    }
    emit(rows)
}
