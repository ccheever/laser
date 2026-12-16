// The harness inserts the unmodified Apple extent function below. A two-item
// scene supplies even IEEE words a real producer might reject on its input.
use std::ffi::c_void;
mod shot;
mod exact_scene {
    pub mod flag { pub const SCROLLS: u32 = 8; }
    #[derive(Default)]
    pub struct ScrollExtent { pub width: f32, pub height: f32 }
}
#[derive(Default)]
struct Node { x: f32, y: f32, width: f32, height: f32, flags: u32 }
#[derive(Default)]
struct Item { node: Node, children: Vec<u32> }
#[derive(Default)]
struct Snapshot { items: [Item;2], value: exact_scene::ScrollExtent }
impl Snapshot {
    fn item(&self, id:u32) -> Option<&Item> { self.items.get(id as usize) }
    fn row<T>(&self, _:u32) -> Option<(&exact_scene::ScrollExtent,())> { Some((&self.value,())) }
}
struct Held { scene: Snapshot }
STOCK_EXTENT

fn main() {
    let cases = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let mut held=Held { scene: Snapshot::default() };
    held.scene.items[0].children.push(1);
    let mut rows=[0;24];
    rows[5]=2;
    rows[7]=1;
    rows[16]=1;
    rows[21]=1;
    let special=[0,0x80000000,0x7f800000,0xff800000,0x7fc00001,1,0x80000001,0x7f7fffff];
    let mut seed=0x85236211u32;
    // The only public result of min/max is a span. Check each native
    // signed-zero tie through that subtraction, preserving both endpoints.
    for a in [0.0f32,-0.0] {
        for b in [0.0f32,-0.0] {
            let (a,b)=std::hint::black_box((a,b));
            let mut geom=[0;10];
            geom[5..9].copy_from_slice(&[a.to_bits(),b.to_bits(),b.to_bits(),a.to_bits()]);
            let answer=shot::ffi::apple_snapshot_extent(&rows,&geom,0,0,0,&mut [0;2]).unwrap();
            let span=a.max(b)-a.min(b);
            assert_eq!([answer as u32,(answer>>32) as u32],[span.to_bits();2]);
        }
    }
    for i in 0..cases {
        let mut bits=[0;6];
        for (j,v) in bits.iter_mut().enumerate() {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            *v=if i%16<8 {special[(i+j)%8]} else {seed};
        }
        let [x,y,width,height,w,h]=bits.map(f32::from_bits);
        held.scene.items[1].node=Node { x,y,width,height,flags:0 };
        held.scene.value=exact_scene::ScrollExtent{width:w,height:h};
        let mut geom=[0;10];
        geom[5..9].copy_from_slice(&bits[..4]);
        let (mut a,mut b)=(0.,0.);
        unsafe { exact_snapshot_scroll_extent(std::ptr::from_ref(&held).cast(),0,&mut a,&mut b); }
        let got=shot::ffi::apple_snapshot_extent(&rows,&geom,0,bits[4],bits[5],&mut [0;2]).unwrap();
        for (word,expected) in [(got as u32,a),((got>>32) as u32,b)] {
            if !expected.is_nan() || !f32::from_bits(word).is_nan() {
                assert_eq!(word,expected.to_bits(),"{bits:?}");
            }
        }
    }
    grid_cases(cases);
    println!("{cases}");
}

struct PixelGrid {
    scale: f64,
    origins: std::collections::BTreeMap<u32,[f64;2]>,
}
STOCK_GRID

fn grid_cases(cases:usize) {
    let special=[0,0x8000000000000000,0x7ff0000000000000,0xfff0000000000000,
        0x7ff8000000000000,1,0x8000000000000001,0x3ff0000000000000];
    let mut seed=0x0123ece1u32;
    for i in 0..cases {
        let mut bits=[0;5];
        for (j,v) in bits.iter_mut().enumerate() {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            *v=if i%16<8 {special[(i+j)%8]} else {((seed as i32 as f64)/65536.).to_bits()};
        }
        let [scale,x,y,w,h]=bits.map(f64::from_bits);
        let mut grid=[0.;3];
        let count=shot::ffi::scene_sparse_update(&mut [0],&mut grid,&[],&[0],&[],true,scale,
            &[],&[],&mut [0;3],&mut [0.;2],&mut [],&mut [0],&mut [0]).unwrap();
        assert_eq!(count,0);
        let expected=PixelGrid{scale:STOCK_SCALE,origins:Default::default()};
        assert_eq!(grid[0].to_bits(),expected.scale.to_bits());
        let rect=[x,y,w,h];
        let mut dst=[0;4];
        assert!(shot::ffi::apple_snapshot_pixels(&[0],&grid,false,0,&rect.map(f64::to_bits),&mut dst).unwrap());
        for (word,want) in dst.into_iter().zip(expected.frame(None,rect)) {
            if !want.is_nan() || !f64::from_bits(word).is_nan() {
                assert_eq!(word,want.to_bits(),"{bits:?}");
            }
        }
    }
}
