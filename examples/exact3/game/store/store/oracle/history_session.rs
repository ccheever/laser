#![allow(unused_imports)]
include!(env!("HISTORY_ABI"));

fn main() {
    let mut s=host::Session::new(2).unwrap();
    let mut read=[0;68];
    for (slot,width) in [(0,64),(1,512)] {
        s.create(slot).unwrap();
        assert!(!s.gs_history_init(slot,0).unwrap());
        assert!(!s.gs_history_turn(slot,1,2).unwrap());
        assert!(!s.gs_history_read(slot,0,&mut read).unwrap());
        assert!(!s.gs_history_announce(slot,0,8).unwrap());
        assert_eq!(s.gs_history_mark(slot,0,3).unwrap(),0);
        assert!(s.gs_history_init(slot,width).unwrap());
        assert!(!s.gs_history_init(slot,width).unwrap());
        let n=width/64;
        let mut bits=vec![0;n as usize];
        for row in 0..width {
            assert_eq!(s.gs_history_mark(slot,row,77+row as u64).unwrap(),78+row as u64);
        }
        assert_eq!(s.gs_history_mark(slot,width,11).unwrap(),0);
        assert_eq!(s.gs_history_mark(slot,0,u64::MAX).unwrap(),0);
        assert!(s.gs_history_turn(slot,1,600).unwrap());
        assert!(s.gs_history_turn(slot,600,610).unwrap());
        assert!(s.gs_history_announce(slot,0,3).unwrap());
        assert!(s.gs_history_announce(slot,0,4).unwrap());
        assert!(!s.gs_history_announce(slot,n,1).unwrap());
        for word in 0..n {
            assert!(s.gs_history_read(slot,word,&mut read).unwrap());
            assert_eq!(&read[..4],&[if word==0 {7} else {0},u64::MAX,600,0]);
            for i in 0..64 {
                let row=word*64+i;
                let mut single=[0];
                assert!(s.gs_history_read(slot,row,&mut single).unwrap());
                assert_eq!(single[0],78+row as u64);
                assert_eq!(single[0],read[4+i as usize]);
            }
        }
        let before=read;
        assert!(!s.gs_history_read(slot,n,&mut read).unwrap());
        assert!(!s.gs_history_read(slot,width,&mut read[..1]).unwrap());
        assert!(!s.gs_history_read(slot,0,&mut read[..67]).unwrap());
        assert_eq!(read,before);
        let mut clock=[u64::MAX-1,9];
        bits[0]=24;
        assert_eq!(s.gs_history_publish(slot,&bits,&mut clock,1,true,false).unwrap(),2);
        assert_eq!(clock,[u64::MAX,1]);
        assert!(s.gs_history_read(slot,0,&mut read).unwrap());
        assert_eq!(read[0],31);
        assert_eq!(&read[7..9],&[u64::MAX,82]);
        bits.fill(u64::MAX);
        assert_eq!(s.gs_history_publish(slot,&bits,&mut clock,900,false,false).unwrap(),1);
        assert_eq!(clock,[u64::MAX,0]);
        assert_eq!(s.gs_history_publish(slot,&bits,&mut clock,901,false,true).unwrap(),0);
        assert_eq!(clock[1],u64::from(width)-1);
        assert!(s.gs_history_read(slot,n-1,&mut read).unwrap());
        assert_eq!(read[66],901);
        assert_eq!(read[67],77+u64::from(width));
        assert!(s.gs_history_turn(slot,910,915).unwrap());
        assert!(s.gs_history_read(slot,0,&mut read).unwrap());
        assert_eq!(&read[..4],&[0,u64::MAX,915,600]);
    }
    for slot in 0..2 { s.destroy(slot).unwrap(); }
}
