fn mode_id<'a>(items:impl Iterator<Item=&'a Modes>,wanted:&Modes)->Option<usize>{
    let packet=refs::tape(&json!([items.collect::<Vec<_>>(),wanted]));
    (laser_forma::forma_export_mode_index(&packet).unwrap() as usize).checked_sub(1)
}
fn dark_axes(axes:&[Value])->Vec<&str>{
    let data=refs::tape(&Value::Array(axes.to_vec()));
    let mut ids=vec![0;axes.len()];
    let n=laser_forma::forma_export_under(&data,&mut ids).unwrap();
    ids[..n as usize].iter().map(|&i|axes[i as usize]["name"].as_str().unwrap()).collect()
}
fn source_sides(s:&str)->[String;2]{split_sides(s,true).unwrap()}
