#[test]
fn clamped_path_with_reused_indices(){
    let key=|n:u32|NodeKey{generation:n%7,index:n/7};
    let slot=ClampSizes::default();
    let mut store=slot.0.borrow_mut();
    for i in 0..513u32{
        assert_eq!(access(&mut store,1,key(i),i*i),None)
    }
    for i in 0..513u32{
        assert_eq!(access(&mut store,0,key(i),0),Some(LayoutUnit::from_raw((i*i)as i32)));
        assert_eq!(access(&mut store,1,key(i),i),Some(LayoutUnit::from_raw((i*i)as i32)));
    }
    for i in 0..513u32{
        assert_eq!(access(&mut store,2,key(i),0),Some(LayoutUnit::from_raw(i as i32)));
        assert_eq!(access(&mut store,0,key(i),0),None)
    }
}
