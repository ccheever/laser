use exact_color::{Wide,Space};
// wide codec
fn same(a:&str,b:&str)->bool{
    laser_forma::forma_export_same_css(a.as_bytes(),b.as_bytes()).unwrap()
}
pub(crate) fn read_css(text:&str)->Option<Wide>{
    let mut buf=[0;40];
    let n=laser_forma::forma_export_read_css(text.as_bytes(),&mut buf).unwrap();
    (n!=0).then(||ColorReader(&buf).wide())
}
pub(crate) fn alike(a:&Wide,b:&Wide)->bool{
    let mut x=vec![];let mut y=vec![];
    cwide(&mut x,*a);cwide(&mut y,*b);
    laser_forma::forma_export_alike(&x,&y,false).unwrap()
}
fn names(text:&str,name:&str)->bool{
    laser_forma::forma_export_names(text.as_bytes(),name.as_bytes()).unwrap()
}
