#![allow(dead_code)]
include!(env!("BYTE_BINDINGS"));

fn main() {
    let mut session = host::Session::new(2).unwrap();
    for col in 0..2 {
        session.create(col).unwrap();
        assert!(!session.gs_column_snapshot(col,1).unwrap());
        assert!(!session.gs_column_init(col,128,4,1920).unwrap());
        assert!(session.gs_column_init(col,64,4,1920).unwrap());
        assert!(!session.gs_column_init(col,512,4,1920).unwrap());
        assert!(!session.gs_column_get(col,0,1,&mut [0;4]).unwrap());
    }
    for line in include_str!(env!("BYTE_CASES")).lines() {
        let a: Vec<u32> = line.split(',').map(|v| v.parse().unwrap()).collect();
        let [op,index,value,own,has_src,src,has,get]: [u32;8] = a.try_into().unwrap();
        if op==9 {
            for col in 0..2 {
                session.destroy(col).unwrap();
                session.create(col).unwrap();
                assert!(session.gs_column_init(col,64,4,1920).unwrap());
            }
        }
        match op {
            0..=3|9 => {
                let col = if op==9 {0} else {op&1};
                let erased = op==2 || op==3;
                assert!(session.gs_column_put(col,index,erased,&value.to_le_bytes()).unwrap());
            }
            4|7|8 => {
                let action = match op {4=>1, 7=>2, _=>3};
                for col in 0..2 {
                    assert!(session.gs_column_snapshot(col,action).unwrap());
                }
            }
            5|6 => {}
            _ => panic!("unknown input"),
        }
        let saved = (op==6) as u32;
        let mut buf = [0;4];
        let present = session.gs_column_get(0,index,saved,&mut buf).unwrap();
        assert_eq!(present,has_src!=0);
        if present { assert_eq!(u32::from_le_bytes(buf), src); }
        let shadow = session.gs_column_get(1,index,saved,&mut buf).unwrap();
        assert_eq!(shadow, own!=0);
        if shadow { assert_eq!(u32::from_le_bytes(buf), get); }
        assert_eq!(has!=0, shadow||present);
    }
    for col in 0..2 { session.destroy(col).unwrap(); }
}
