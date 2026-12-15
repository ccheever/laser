use std::io::{self,BufRead};
fn main(){
    let mut buf=vec![0;8192];
    let mut max=0;
    for tag in io::stdin().lock().lines(){
        let tag=tag.unwrap();
        let expected=contract_lower::formats::record(&tag);
        let n=cl_ffi::cl_formats_record(tag.as_bytes(),&mut buf).unwrap() as usize;
        assert_eq!(&buf[..n],expected.as_bytes(),"{tag}");
        assert_eq!(cl_ffi::cl_formats_record(tag.as_bytes(),&mut buf[..n-1]).unwrap(),u32::MAX);
        max=max.max(n);
        println!("{tag}\t{n}\t{max}");
    }
}
