fn frame_posted(size:[U;2])->LeafMetrics{
    let d=frame_bridge(34,size[0].raw() as u32,size[1].raw() as u32);
    let pair=|i:usize|MinMaxSizes{min_content:U::from_raw(d[i] as i32),max_content:U::from_raw(d[i+1] as i32)};
    LeafMetrics{size:[U::from_raw(d[0] as i32),U::from_raw(d[1] as i32)],has_natural_size:d[2]!=0,
        contributions:[pair(3),pair(5)],ratio:None,baseline:None}
}
