#![allow(dead_code)]
mod k { include!("abi/unit.rs"); }

fn main() {
    let mut rows = [k::RcSpatialMesh::default(); 2];
    let mut spare = k::RcSpatialMesh { stamp: 17, ..Default::default() };
    let mut changes = [k::RcSpatialUpdate::default(); 64];
    rows[1].stamp=1;
    assert_eq!(k::rc_spatial_publish(&mut rows,&mut spare,false,&[],1,u32::MAX).unwrap(),0);
    assert_eq!(rows[1].stamp,1);
    for (i,c) in changes.iter_mut().enumerate() {
        c.local.lo_z = i as u32;
    }
    assert_eq!(k::rc_spatial_publish(&mut rows,&mut spare,false,&changes,1,u32::MAX).unwrap(),0x100000001);
    assert_eq!((rows[0].local.lo_z,rows[0].stamp,rows[1].stamp),(63,1,0));
    assert_eq!(spare.stamp,17);
    changes[0].index=2;
    assert_eq!(k::rc_spatial_publish(&mut rows,&mut spare,true,&changes[..1],2,1).unwrap(),0x100000001);
    assert_eq!(spare.stamp,1);
    let ids=[1,u32::MAX,2,0];
    for (i,expect) in [2,2,2,3,4].into_iter().enumerate() {
        assert_eq!(k::rc_spatial_match_page(&rows,&spare,true,&ids,i as u32,1).unwrap(),0x100000000|expect);
    }
    assert_eq!(k::rc_spatial_match_page(&rows,&spare,false,&[],0,1).unwrap(),0x100000000);
}
