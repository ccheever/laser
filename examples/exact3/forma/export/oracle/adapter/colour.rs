// half codec
fn colour_json(h:Half)->(Value,bool){
    let mut raw=vec![];chalf(&mut raw,h);
    let out=refs::receive(|dst|laser_forma::forma_export_colour(&raw,dst).unwrap());
    let mut at=4;
    (crate::import::json_at(&out,&mut at),out[0]!=0)
}
fn reads_as(value:&Value,h:Half)->bool{
    let mut raw=vec![];chalf(&mut raw,h);
    colour(value).is_some_and(|v|laser_forma::forma_export_reads(&raw,v.as_bytes()).unwrap())
}
fn rendered(h:Half)->Wide{
    let mut raw=vec![];chalf(&mut raw,h);
    let mut out=[0;40];
    assert_eq!(laser_forma::forma_export_rendered(&raw,&mut out).unwrap(),40);
    ColorReader(&out).wide()
}
