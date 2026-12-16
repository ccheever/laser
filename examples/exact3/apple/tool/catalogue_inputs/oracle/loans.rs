mod k { include!(concat!(env!("W"),"/abi/catalogue.rs")); }
fn main(){
    #[cfg(batch)] batch();
    #[cfg(handoff)] handoff();
}

#[cfg(batch)]
fn batch(){
    let mut commands=[k::AtRecipeRange::default();2];
    let mut args=[k::AtSpan::default();12];
    let mut fields=[k::AtSpan::default();10];
    let mut sizes=[99;2];
    let mut bytes=[0;64];
    let data=b"-pz--targett--target-dirx-pa--targett";
    let cuts=[0,2,3,11,12,24,25,0,2,3,11,12];
    for bad in 0..=5 {
        let mut counts=[6,4];
        if bad==5 {counts[1]=3;}
        let status=k::at_catalogue_batch(data,&cuts,&counts,true,&mut commands[..if bad==0{1}else{2}],
            &mut args[..if bad==1{9}else{10}],&mut fields[..if bad==2{9}else{10}],
            &mut bytes[..if bad==3{data.len()-1}else{data.len()}],&mut sizes[..if bad==4{1}else{2}]).unwrap();
        assert_eq!(status,3);
        assert_eq!(sizes,[99,99]);
        assert_eq!(bytes,[0;64]);
    }
    for (input,layout,n,want) in [
        (&b"--targety"[..],&[0,8,9][..],2,1),(&b"-pz"[..],&[0,2,3][..],2,2),
        (&b"-p"[..],&[0,2][..],1,1),(&b""[..],&[0][..],0,1)]{
        assert_eq!(k::at_catalogue_batch(input,layout,&[n],true,&mut commands,&mut args,&mut fields,&mut bytes,&mut sizes).unwrap(),want);
    }
    for collect in [true,false] {
        assert_eq!(k::at_catalogue_batch(data,&cuts,&[6,4],collect,&mut commands,&mut args,&mut fields,&mut bytes,&mut sizes).unwrap(),0);
        assert_eq!(sizes,if collect{[2,1]}else{[0,0]});
        assert_eq!(&bytes[..data.len()],data);
        assert_eq!((commands[1].start,commands[1].count),(6,4));
        assert_eq!((args[9].start,args[9].length),(36,1));
        assert_eq!(fields[5].start,u32::MAX);
        for (i,ch) in [(0,b'z'),(1,b't'),(2,b'x'),(3,b'a'),(4,b't'),(6,b'a'),(7,b'z'),(8,b't')] {
            if !collect && i>=6 {continue}
            assert_eq!(bytes[fields[i].start as usize],ch);
            assert_eq!(fields[i].length,1);
        }
    }
}

#[cfg(handoff)]
fn handoff(){
    let none=u32::MAX;
    let mut rows=[k::AtInputs::default()];
    assert!(!k::at_catalogue_open(0,&mut []).unwrap());
    assert!(!k::at_catalogue_refuse(0,&mut []).unwrap());
    assert!(!k::at_catalogue_seal(true,&mut []).unwrap());
    assert!(!k::at_catalogue_bypassed(&[]).unwrap());
    assert!(k::at_catalogue_open(none,&mut rows).unwrap());
    assert!(!k::at_catalogue_refuse(none,&mut rows).unwrap());
    assert!(!k::at_catalogue_seal(false,&mut rows).unwrap());
    assert!(!k::at_catalogue_bypassed(&rows).unwrap());
    assert!(k::at_catalogue_refuse(0,&mut rows).unwrap());
    assert!(!k::at_catalogue_refuse(1,&mut rows).unwrap());
    assert!(k::at_catalogue_bypassed(&rows).unwrap());
    assert!(k::at_catalogue_seal(true,&mut rows).unwrap());
    let r=rows[0];
    assert_eq!((r.common,r.host_library_directory,r.bypass),(1,0,0));
    assert_eq!([r.loader,r.snapshot,r.wrapper,r.covered,r.packages,r.targets,r.common_files,r.exempt,r.source_owners,r.source_roots,r.shared_watch],[0;11]);
    assert!(k::at_catalogue_open(11,&mut rows).unwrap());
    assert!(k::at_catalogue_seal(false,&mut rows).unwrap());
    assert_eq!((rows[0].common,rows[0].host_library_directory,rows[0].bypass),(0,none,11));
    let mut snap=[k::AtSnapshot::default()];
    assert!(!k::at_catalogue_snapshot_new(&mut []).unwrap());
    assert!(!k::at_catalogue_listing(&mut []).unwrap());
    assert!(k::at_catalogue_snapshot_new(&mut snap).unwrap());
    assert_eq!((snap[0].listing,snap[0].files,snap[0].library_directories,snap[0].manifests),(none,0,0,0));
    assert!(k::at_catalogue_listing(&mut snap).unwrap());
    assert_eq!(snap[0].listing,0);
    assert!(!k::at_catalogue_listing(&mut snap).unwrap());
    let mut req=[k::AtRecipeRead::default()];
    assert!(!k::at_catalogue_read_begin(0,none,false,false,&mut req).unwrap());
    assert!(!k::at_catalogue_read_begin(0,0,false,false,&mut []).unwrap());
    assert!(!k::at_catalogue_read_complete(0,0,4,0,0,0,&mut []).unwrap());
    for watched in [false,true] {
        for optional in [false,true] {
            for error in [-1,0,2,13] {
                assert!(k::at_catalogue_read_begin(97,3,watched,optional,&mut req).unwrap());
                let saved=req;
                assert!(!k::at_catalogue_read_complete(98,1,req[0].request.op,3,0,0,&mut req).unwrap());
                assert_eq!(req,saved);
                let seq=if watched {1} else {
                    assert!(k::at_catalogue_read_complete(97,1,4,3,0,0,&mut req).unwrap());
                    2
                };
                assert!(k::at_catalogue_read_complete(97,seq,8,3,error,1<<34,&mut req).unwrap());
                let r=req[0];
                assert_eq!(r.request.op,0);
                assert_eq!(r.outcome,if error==0{1}else if optional&&error==2{2}else{3});
                assert_eq!(r.count,if error==0{1<<34}else{0});
                assert_eq!(r.error,error);
                assert!(!k::at_catalogue_read_complete(97,seq,8,3,error,0,&mut req).unwrap());
            }
        }
    }
}
