mod pictures {include!(env!("TINY_PICTURE_SRC"));}
fn pair(i:u32,k:bool)->u64{
    let mut a=[0;64];
    a[i as usize%64]=1;
    let b=[0;64];
    let (count,x,y)=if k {
        let d=ffi::gnp_diff(&a,&b,8,2).unwrap();
        (d.count,d.left,d.top)
    } else {
        let d=pictures::differs(&a,&b,[8,2]).unwrap().unwrap();
        (d.pixels as u32,d.within[0],d.within[1])
    };
    (count+x+y).into()
}
