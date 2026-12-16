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
