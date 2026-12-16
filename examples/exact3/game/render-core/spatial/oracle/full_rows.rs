#![allow(dead_code)]
mod k { include!("abi/unit.rs"); }

fn main() {
    let mut rows = vec![k::RcSpatialBand::default();513];
    for (i,row) in rows.iter_mut().enumerate() {
        row.key=i as u64;
        row.present=1;
    }
    assert_eq!(k::rc_spatial_compact(&mut rows,513,false).unwrap(),0);
    assert_eq!(k::rc_spatial_compact(&mut rows[..512],512,false).unwrap(),512);
    let mut out=[0;1026];
    let planes=[0;54];
    assert_eq!(k::rc_spatial_filter(&rows,513,0,512,0,&planes,&mut out).unwrap(),0);
    assert_eq!(k::rc_spatial_filter(&rows[..512],512,0,512,0,&planes,&mut out[..1024]).unwrap(),
               (512u64<<32)+2);
    assert_eq!(out[..2],[0,512]);
    assert_eq!(k::rc_spatial_filter(&rows,512,0,512,0,&planes,&mut out[..1023]).unwrap(),0);
    rows[1].key=0;
    rows[1].present=0;
    assert_eq!(k::rc_spatial_compact(&mut rows,512,false).unwrap(),511);
    assert_eq!((rows[0].key,rows[0].end,rows[0].present),(0,2,0));
}
