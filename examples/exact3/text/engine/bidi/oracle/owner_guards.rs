// Direct API tests. These do not contribute to the native call trace.
#[cfg(direction)]
include!(concat!(env!("TMPDIR"),"/te_direction/te_direction.rs"));
#[cfg(css)]
include!(concat!(env!("TMPDIR"),"/te_css/te_css.rs"));

#[test]
#[cfg(css)]
fn projected_pages(){
    let mut job=host::Session::new(1).unwrap();
    job.create(0).unwrap();
    assert!(job.begin(0,1,5,1,false,0,&[u32::MAX,u32::MAX,63]).unwrap());
    for (a,b,ch) in [(0,1,'a'),(1,4,'ก'),(4,5,'b')] {
        assert_eq!(job.add(0,&[a,b,ch as u32,0,0,0,0,0,0,9,a,b,0]).unwrap(),1);
    }
    let mut buf=[0;3];
    let mut meta=[0;3];
    assert!(!job.projection(0,&mut buf,&mut meta).unwrap());
    assert!(job.seal(0).unwrap());
    assert!(!job.projection(0,&mut buf,&mut [0,4,0]).unwrap());
    assert!(job.projection(0,&mut buf,&mut meta).unwrap());
    assert_eq!((meta,buf[0]),([1,1,0],b'a'));
    assert!(!job.projection(0,&mut buf[..2],&mut meta).unwrap());
    assert!(job.projection(0,&mut buf,&mut meta).unwrap());
    assert_eq!(meta,[3,2,0]);
    assert_eq!(buf,"ก".as_bytes());
    assert!(job.projection(0,&mut buf,&mut meta).unwrap());
    assert_eq!((meta,buf[0]),([1,3,1],b'b'));
    assert!(job.projection(0,&mut [],&mut meta).unwrap());
    assert_eq!(meta,[0,3,1]);
}

#[test]
#[cfg(direction)]
fn repeated_pages(){
    let mut job=host::Session::new(1).unwrap();
    job.create(0).unwrap();
    assert!(job.start(0,b"a(",6,0,255,true,false,true,254).unwrap());
    assert_eq!(job.poll(0,b"a(").unwrap(),-3);
    assert!(!job.start(0,b"b)ab",7,0,255,true,false,true,254).unwrap());
    assert!(job.start(0,b"b)ab",6,0,255,true,false,true,254).unwrap());
    assert_eq!(job.poll(0,b"a(").unwrap(),1);
    assert_eq!(job.poll(0,b"a(").unwrap(),4);
    let mut info=[0;3];
    assert!(job.summary(0,&mut info).unwrap());
    assert_eq!(info,[0,2,1]);
    let mut current=[0;6];
    assert!(job.checkpoint(0,0,&mut current).unwrap());
    assert_eq!(current[0],1);
    assert_eq!(job.poll(0,b"b)ab").unwrap(),0);
    assert!(job.summary(0,&mut info).unwrap());
    assert_eq!(info,[0,4,2]);
    let mut row=[0;6];
    assert!(job.checkpoint(0,0,&mut row).unwrap());
    assert_eq!(row[0],5);
    assert_eq!(job.steps(0).unwrap(),12);
    job.destroy(0).unwrap();
    job.create(0).unwrap();
    for part in ["aaa","א"] {
        assert!(job.start(0,part.as_bytes(),5,255,255,false,true,false,0).unwrap());
    }
    for (part,status) in [("aaa",2),("א",3),("aaa",2),("א",0)] {
        assert_eq!(job.poll(0,part.as_bytes()).unwrap(),status);
    }
    assert!(job.summary(0,&mut info).unwrap());
    assert_eq!(info,[0,4,0]);
}

#[test]
#[cfg(direction)]
fn invalid_line_loans(){
    let mut job=host::Session::new(1).unwrap();
    for (cls,level,hyphen,status) in [(22,0,1,1),(23,0,1,4),(23,255,1,1),(23,255,0,4),
                                        (0,256,1,1),(0,257,1,4)]{
        job.create(0).unwrap();
        assert!(job.line_begin(0,0,1,0,hyphen,2).unwrap());
        assert_eq!(job.index(0,false).unwrap(),0);
        assert_eq!(job.step(0,cls,level).unwrap(),status);
        job.destroy(0).unwrap();
    }
    job.create(0).unwrap();
    assert!(job.line_begin(0,0,1,0,u32::MAX,0).unwrap());
    assert!(!job.copy_line(0,&mut [0],&mut []).unwrap());
    assert_eq!(job.step(0,9,0).unwrap(),1);
    while job.step(0,0,0).unwrap()!=0 {}
    assert!(!job.copy_line(0,&mut [0;2],&mut [0]).unwrap());
    assert!(!job.copy_line(0,&mut [0],&mut [0;2]).unwrap());
    assert!(job.copy_line(0,&mut [0],&mut [0]).unwrap());
}

#[test]
#[cfg(scarce)]
fn refused_order(){
    let mut job=host::Session::new(1).unwrap();
    job.create(0).unwrap();
    assert!(job.line_begin(0,0,2,0,u32::MAX,0).unwrap());
    for _ in 0..4 {assert_eq!(job.step(0,9,0).unwrap(),1);}
    // The second emitted index would exceed the four-byte order budget.
    assert_eq!(job.step(0,9,0).unwrap(),4);
    assert!(!job.policy(0,0,1).unwrap());
    assert!(!job.copy_line(0,&mut [0;2],&mut [0]).unwrap());
}

#[test]
#[cfg(css)]
fn projection_terminal_offsets(){
    let mut job=host::Session::new(1).unwrap();
    job.create(0).unwrap();
    let seed=[u32::MAX,u32::MAX,63];
    assert!(job.begin(0,1,6,1,false,0,&seed).unwrap());
    assert_eq!(job.add(0,&[0,3,0xe01,0,0,0,0,0,0,9,0,3,0]).unwrap(),1);
    assert!(!job.seal(0).unwrap());
    assert_eq!(job.add(0,&[3,6,(8<<24)|0xfffc,0,0,0,0,0,0,9,3,6,0]).unwrap(),0);
    assert!(job.seal(0).unwrap());
    assert!(job.sync(0,35).unwrap());
    assert_eq!(job.steps(0).unwrap(),35);
    let mut req=[0;4];
    assert_eq!(job.language(0,&mut req).unwrap(),2);
    assert_eq!(job.word(0,req[3],3).unwrap(),0);
    assert!(job.reply(0,req[3],true).unwrap());
    assert_eq!(job.language(0,&mut req).unwrap(),0);
    assert!(job.cluster(0,3).unwrap());
    assert_eq!(job.poll(0).unwrap(),0);
    let mut offsets=[0];
    assert!(job.segment(0,0,&mut offsets).unwrap());
    assert_eq!(offsets,[6]);
    job.destroy(0).unwrap();
    job.create(0).unwrap();
    assert!(job.begin(0,1,1,1,false,0,&seed).unwrap());
    assert_eq!(job.add(0,&[0,1,97,0,0,0,0,0,0,9,0,1,0]).unwrap(),1);
    assert!(job.seal(0).unwrap());
    assert!(!job.inject(0,1,4).unwrap());
    assert!(!job.inject(0,2,3).unwrap());
    assert!(job.inject(0,1,3).unwrap());
    assert_eq!(job.restore(0).unwrap(),0);
    assert_eq!(job.count(0).unwrap(),1);
    assert_eq!(job.restore(0).unwrap(),-3);
}
