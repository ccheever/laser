mod abi { include!("tabs.rs"); }
use abi::*;

fn main(){
    let mut dst=[0;8];
    assert_eq!(cp_tabs_order(&[0,0,0,1,1,2],&[],0,1,&mut dst).unwrap(),3);
    assert_eq!(&dst[..6],&[1,0,0,1,2,1]);
    let rows=[0,0,0,0,0,0,0,0,8];
    assert_eq!(cp_tabs_open(&rows,&mut dst).unwrap(),1);
    assert_eq!(dst[0],8);
    assert_eq!(cp_tabs_direct(&[2,9,0,0,0,40],2).unwrap(),(1<<32)+9);
    let mut plan=vec![24,24,24,36,36,38,1,2,3,4,0,0,
        0,0,0,2,1,0,2,1,2,0,0,0];
    plan.extend([0,2,0,0,0,3,0,0,0,1,0,6,6,8]);
    assert_eq!(cp_tab_panels(&plan,b"\x02\0\0\0\0\x28tabpanel",&mut dst).unwrap(),1);
    assert_eq!(&dst[..2],&[1,1]);
    assert_eq!(cp_tabs_window_at(false,5,&[3,5]).unwrap(),3);
    assert_eq!(cp_tabs_window_selection(true,false,true,true,true,false,true).unwrap(),6);
    assert_eq!(cp_tabs_kept_window(true,true,&[0,2],&mut dst).unwrap(),2);
    assert_eq!(&dst[..4],&[1,0,1,1]);
    let mut tops=[0];
    let mut sizes=[0;2];
    dst.fill(99);
    assert_eq!(cp_tabs_facts(&[0,7,0,1,0,0],&[7],&[],&[],b"k",&mut dst,&mut tops,&mut sizes).unwrap(),0);
    assert_eq!(sizes,[1,1]);
    assert_eq!(tops,[7]);
    assert_eq!(&dst[..6],&[0,0,1,1,0,0]);
    assert_eq!(cp_tab_regions_with(7,true).unwrap(),(1<<32)+7);
    assert_eq!(cp_tabs_forest(false,false,true).unwrap(),2);
    assert!(cp_tabs_informs(1).unwrap());
    assert!(cp_tabs_waits(1).unwrap());
    assert!(cp_tabs_collecting(true,true).unwrap());
    assert!(cp_tabs_window_link(true,true).unwrap());
    assert_eq!(cp_tabs_rows(true,false).unwrap(),2);
    assert_eq!(cp_tabs_gate(&[5],5,false,false).unwrap(),2);
    assert!(cp_tabs_pass(0,1,1).unwrap());
    assert!(cp_tabs_turn(true,false,true,false,true,false).unwrap());
    let mut flags=[0;2];
    assert_eq!(cp_tabs_patch(&[0],&[1],&[1],&mut flags).unwrap(),1);
    assert_eq!(flags,[1,1]);
}
