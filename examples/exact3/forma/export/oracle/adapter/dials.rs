use exact_color::{Wide,Space};
// wide codec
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
