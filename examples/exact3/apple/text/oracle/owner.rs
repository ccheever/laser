#[allow(dead_code, unused_imports)] #[path="styledabi/styled.rs"] mod styled;
#[allow(dead_code, unused_imports)] #[path="bucketabi/bucket.rs"] mod bucket;

fn main() {
    let mut a=styled::host::Session::new(1).unwrap();
    a.create(0).unwrap();
    let mut rows=[0;46];
    let mut buf=[0;25];
    let mut m=[0;3];
    let mut loan=[0u32;29];
    assert!(!a.finish(0,0).unwrap());
    assert!(a.publish(0,0,0,false,&mut rows,&mut buf,&mut m,&mut loan).unwrap()==0);
    assert!(!a.append(0,&[255],&[0;14],false).unwrap());
    assert!(a.append(0,b"x",&[0;14],false).unwrap());
    assert!(a.append(0,b"",&[0;26],true).unwrap());
    assert!(!a.append(0,b"",&[0;26],true).unwrap());
    assert_eq!(a.size(0).unwrap(),25);
    assert!(a.publish(0,0,0,false,&mut rows,&mut buf[..24],&mut m,&mut loan).unwrap()==0);
    assert_eq!(a.publish(0,3,0,false,&mut rows,&mut buf,&mut m,&mut loan).unwrap(),0);
    assert_eq!(a.publish(0,1,0,false,&mut rows,&mut buf,&mut m,&mut loan[..28]).unwrap(),0);
    assert_eq!(a.publish(0,1,0,false,&mut rows,&mut buf,&mut m,&mut loan).unwrap(),1);
    assert_eq!(loan[0],0x80000000);
    assert_eq!(&buf,b"xnormalnormalnormalnormal");
    assert_eq!(&rows[12..18],&[1,6,7,6,0,1]);
    assert_eq!(m,[0x7fc00000;3]);
    assert!(a.publish(0,0,0,false,&mut rows,&mut buf,&mut m,&mut loan).unwrap()==0);
    assert!(a.finish(0,-1).unwrap());
    assert!(!a.finish(0,0).unwrap());
    assert!(!a.append(0,b"x",&[0;14],false).unwrap());
    a.destroy(0).unwrap();
    assert!(a.size(0).is_err());
    a.create(0).unwrap();
    assert_eq!(a.size(0).unwrap(),0);
    for (kind,bits,space,canvas,action,width) in [
        (0,0x80000000,0,false,1,0),(0,0x7fc12345,0,true,3,0x7fc12345),
        (1,0,2,false,1,0x7f800000),(1,0,4,false,1,0x7f800000),
        (1,0,0,true,2,0x80000000),(2,0,0,true,1,0x7f800000)]{
        let mut p=[0;26];
        p[20]=space;
        p[17]=13;
        assert!(a.append(0,b"",&p,true).unwrap());
        assert_eq!(a.publish(0,kind,bits,canvas,&mut rows,&mut buf,&mut m,&mut loan).unwrap(),action);
        assert_eq!(loan[0],width);
        assert_eq!(rows[19],13);
        if action==2 {
            assert_eq!(loan[1+19],0);
            assert_eq!(loan[1+22],4);
        }
        assert!(a.finish(0,0).unwrap());
        a.destroy(0).unwrap();
        a.create(0).unwrap();
    }
    let mut b=bucket::host::Session::new(2).unwrap();
    b.create(0).unwrap();
    b.create(1).unwrap();
    let key=[0;26];
    for i in 0..9 {
        assert!(b.commit(0,b"label",&key,0,i,1,2,i).unwrap());
        assert!(b.hit(0,b"label",&key,0,i,&mut m).unwrap());
        assert_eq!(m,[1,2,i]);
    }
    assert!(!b.hit(1,b"label",&key,0,8,&mut m).unwrap());
    assert!(!b.hit(0,b"label",&key,0,0,&mut m).unwrap());
    assert!(!b.commit(0,b"label",&key,0,9,1,2,0x7f800000).unwrap());
    assert!(b.hit(0,b"label",&key,0,1,&mut m).unwrap());
    b.destroy(0).unwrap();
    b.create(0).unwrap();
    assert!(!b.hit(0,b"label",&key,0,1,&mut m).unwrap());
}
