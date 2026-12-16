for i in 0..n {
    let mut row=[f(i,draw()),f(i+5,draw()),f(i+11,draw()),f(i+15,draw())];
    let down=f(i+27,draw());
    let mut group=Extent{above:row[0],below:row[1]};
    let child=Extent{above:row[2],below:row[3]};
    let op=(draw()%3) as u32;
    match op {
        0=>group.include(child,down),
        1=>group.grow(child,VerticalAlign::Top),
        _=>group.grow(child,VerticalAlign::Bottom),
    }
    assert!(k::te_extent(arm,&mut row,op,down).unwrap());
    assert!(same(row[0],group.above) && same(row[1],group.below),"extent {i} {row:?} {} {}",group.above,group.below);
    done+=1;
}
