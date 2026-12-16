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
    assert_eq!(b.window_slot(0,0).unwrap(),0);
    assert_eq!(b.window_slot(0,u64::MAX).unwrap(),127);
    assert_eq!(b.window_slot(0,128).unwrap(),0);
    let miss=u64::MAX;
    for i in 0..22 {
        let mut style=[0;14];
        let mut p=[0;26];
        style[0]=0x41000000;
        p[0]=style[0];
        if i==11 {style[1]=1;}
        if i==12 {p[12]=9;}
        if i==13 {style[0]=0x7fc00001;p[0]=style[0];}
        if i==14 {style[8]=0x80000000;}
        if i==15 {style[7]=1;}
        let code=b.candidate(0,match i {1=>0,2=>2,_=>1},if i==3 {257}else{256},
            &style[..if i==16 {13}else{14}],&p,i==4,
            if i==5 {1}else{0x80000000},if i==6 {0xff800000}else{0},
            if i==7 {0}else{2},u64::from(i==8),u64::from(i==9),u64::from(i==10),
            match i {17=>1,18=>2,19=>3,_=>0},13).unwrap();
        let expected=match i {0|14|20|21=>0x410000000000000d,17=>0x41000000ffffffff,18=>0x41000000fffffffe,_=>miss};
        assert_eq!(code,expected,"candidate {i}");
    }
    let mut axis=[0;16];
    axis[12]=1;
    axis[14]=0x77676874;
    let mut p=[0;28];
    p[..16].copy_from_slice(&axis);
    for (x,y,ok) in [(0,0x80000000,true),(1,0,false),(0x7fc00001,0x7fc00001,false)]{
        axis[15]=x;
        p[15]=y;
        assert_eq!(b.candidate(0,1,0,&axis,&p,false,0,0,2,0,0,0,0,0).unwrap()!=miss,ok);
    }
    // Distinguish float slots from integers and axes from feature tags.
    for slot in (0..18).filter(|i| !matches!(i,12|13)) {
        for (x,y) in [(0,0x80000000),(0xffc12345,0xffc12345)] {
            let mut s=[0;18];
            s[12]=1;
            s[13]=1;
            s[14]=0x77676874;
            s[16]=0x6c696761;
            let mut p=[0;30];
            p[..18].copy_from_slice(&s);
            s[slot]=x;
            p[slot]=y;
            let same=match slot {
                0|3|7|8|15=>f32::from_bits(x)==f32::from_bits(y),
                _=>x==y,
            };
            let code=b.candidate(0,1,0,&s,&p,false,0,0,2,0,0,0,0,0).unwrap();
            assert_eq!(code!=miss,same,"slot={slot} x={x:x} y={y:x}");
        }
    }
}
