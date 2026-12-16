let valid = 0xffffe ^ (1<<10) ^ (1<<11);
let mut masks = vec![0,1,valid,valid & !(1<<4),u32::MAX];
for i in 0..20 {
    masks.push(valid ^ (1<<i));
    masks.push(1023 ^ (1<<i));
}
for i in 0..32 { masks.push(i); }
for mask in masks {
    for (styles,base,cells,kind) in [(1,0,1024,0),(1,1,1025,2),(1,2,1023,1),(2,0,1,3),(0,0,0,0)] {
        let mut row = vec![0,mask,styles,base,cells,kind];
        row.extend(te_fact(mask,styles,base,cells,kind));
        emit(&row);
    }
}
for space in [0.,-0.,0.125,9.5,33.125] {
    for (option,size,length) in [
        (None,8.,false),
        (Some(TabSize::Spaces(3.5)),3.5,false),
        (Some(TabSize::Length(LayoutUnit::from_raw(72))),1.125,true),
    ] {
        let (interval, minimum)=te_tab(space,option,8.);
        let mut row = vec![1,length as u32];
        for v in [space,size,interval,minimum] {
            row.extend([v.to_bits() as u32,(v.to_bits()>>32) as u32]);
        }
        emit(&row);
    }
}
