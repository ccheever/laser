// Only the Rust oracle computes reference membership and tiers. Exercise
// generated tables one at a time, including tables absent from fixtures.
use exact_scene::{Host,Kind,Side,Sides,Table,Visit};
use shot::ffi as k;

#[derive(Default)]
struct Trials { tables: usize, queries: usize }
impl Visit for Trials {
    fn side<R:Side>(&mut self) {
        self.tables+=1;
        let name=R::TABLE.name().as_bytes();
        let mut sides=Sides::default();
        for id in [0,4,6,u32::MAX as u64,u32::MAX as u64+1,u64::MAX] {
            R::of_mut(&mut sides).insert(id,(R::default(),String::new()));
        }
        let keys:Vec<_>=R::of(&sides).keys().copied().collect();
        let cols=[R::TABLE as u32,R::BY_NODE as u32,keys.len() as u32,name.len() as u32];
        for node in [0,1,4,5,6,7,u32::MAX] {
            let mut got=[u32::MAX];
            let n=k::apple_snapshot_tables(&cols,&keys,node,&mut got).unwrap();
            let present=R::BY_NODE && R::of(&sides).contains_key(&u64::from(node));
            assert_eq!(n,present as i64);
            let template=Table::named("RowTemplate");
            let mask=if present && template!=Some(R::TABLE) {
                exact_scene::Header::table_bit(R::TABLE as u32)
            } else { 0 };
            assert_eq!(k::apple_snapshot_mask(&got[..n as usize],template.map_or(u32::MAX,|t|t as u32)).unwrap(),mask);
            for raw in 0..=u8::MAX as u32 {
                let Some(kind)=Kind::of(raw) else { continue };
                for flags in [0,exact_scene::flag::FOCUSABLE] {
                    let want=sides.tier(node,Host::Uikit,kind.tier(Host::Uikit,flags));
                    let got=k::apple_snapshot_uikit(&cols,&keys,name,node,raw,Kind::Canvas as u32,flags,0,0).unwrap();
                    assert_eq!(got,want as u32,"{:?} {kind:?} {node} {flags}",R::TABLE);
                    self.queries+=1;
                }
            }
        }
    }
}

fn main() {
    std::hint::black_box(exact_apple_session::exact_snapshot_create as unsafe extern "C" fn() -> *mut std::ffi::c_void);
    let mut trials=Trials::default();
    exact_scene::each_side(&mut trials);
    println!("{} {}",trials.tables,trials.queries);
}
