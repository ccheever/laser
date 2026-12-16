// Each witness must change if the corresponding binding returns early.
#[allow(dead_code)]
mod k { include!(env!("FRAME_ABI")); }
use k::*;
fn main() {
    assert!(gc_read_contains(0,&[1],64).unwrap());
    assert!(gc_read_contains(1,&[],0).unwrap());
    assert_eq!(gc_frames_decide(false,false,1,2).unwrap(),2);
    assert_eq!(gc_frames_epoch(true,1,&[3,8]).unwrap(),8);
    let mut columns=[0;195];
    let mut kinds=[0;12];
    assert!(gc_frames_change_own(1,&[1],&mut columns,true).unwrap());
    assert_eq!((columns[0],columns[192]),(1,1));
    assert!(gc_frames_change_other(2,2,&mut columns,&mut kinds,true).unwrap());
    assert_eq!((kinds[2],kinds[11]),(1,1));
    let mut work = [91; 15];
    assert!(gc_frames_report(&mut work, true, true).unwrap());
    assert_eq!(work, [0; 15]);
    assert_eq!(gc_frames_pair(u32::MAX, 0, 0, b"same", 0, 0, b"same").unwrap(), 2);
    assert_eq!(gc_frames_pair(u32::MAX, 1, 0, b"same", 0, 0, b"same").unwrap(), 3);
    assert!(gc_frames_outside_due(2,7,5).unwrap());
    assert_eq!(gc_frames_piece(7,7,3,3,0,b"sky",b"sky",&mut [0]).unwrap(),2);
    let first=gc_frames_cleanup(0,0,1,true,true,false,true,false,false).unwrap();
    assert_eq!((first.action, first.index),(1,0));
    let mut ids=[9,2,9];
    let order=gc_frames_order(&mut ids,false).unwrap();
    assert_eq!((order.count,&ids[..2]), (2,&[2,9][..]));
    assert!(gc_frames_sparse(false,false,false,false,1,2049).unwrap());
    assert!(gc_frames_all(false,false,true,false,3,3,false,false,false).unwrap());
    assert_eq!(gc_frames_charge(u64::MAX-1,2).unwrap(),u64::MAX);
    assert!(gc_frames_reset_sequence(false,false).unwrap());
    assert_eq!(gc_frames_turn(true,true,23,24,false).unwrap(),750);
    assert!(gc_frames_due(1<<32,(1<<32)+1,(1<<32)+1).unwrap());
    assert_eq!(gc_frames_since(false,91).unwrap(),91);
    assert!(gc_frames_full(false,false,false).unwrap());
    assert!(gc_frames_fault(1<<63,63).unwrap());
    assert_eq!(gc_sim_seed_present(0,63).unwrap(),1<<63);
    assert!(gc_frames_retains(true,1,1).unwrap());
    assert!(gc_frames_conflict(true,true,true,false).unwrap());
    assert!(gc_frames_release_writer(5,1).unwrap());
    assert_eq!(gc_frames_delta(0,0,1,0,0,0,false,true).unwrap().action,5);
    for (action, expected) in [(7, 7), (8, 8), (9, 8), (u32::MAX, 8)] {
        assert_eq!(gc_frames_delta(action,0,0,0,0,0,false,true).unwrap().action,expected);
    }
    assert_eq!(gc_frames_fold_step(1,0,5).unwrap(),4);
}
