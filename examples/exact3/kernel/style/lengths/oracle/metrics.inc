pub fn named(text:&str)->Option<&'static crate::Metric>{
    crate::METRICS.get(laser_style::ks_len_named(text.as_bytes()).unwrap() as usize)
}
pub fn length_in(index:usize,column:Column,em:f32,rem:f32)->Option<f32>{
    let _=&crate::METRICS[index];
    let mut v=[0.];
    laser_style::ks_len_metric(index as u32,column as u32,false,em,rem,&mut v).unwrap().then_some(v[0])
}
pub fn number_in(index:usize,column:Column)->Option<f32>{
    let _=&crate::METRICS[index];
    let mut v=[0.];
    laser_style::ks_len_metric(index as u32,column as u32,true,0.,0.,&mut v).unwrap().then_some(v[0])
}
