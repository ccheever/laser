fn main(){
    use std::{ffi::OsStr,os::unix::ffi::OsStrExt,path::Path};
    let trials=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let samples:&[&[u8]]=&[b"",b"/",b".",b"./",b"x",b"./x",b"x/",b"x/.",b"x//.",b"../x",b"\xff",b"\xff/.",b"/x/y",b"//x/./y/"];
    let mut seed=421u64;
    let mut next=|n:usize|{
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed>>32) as usize%n
    };
    for i in 0..trials {
        let mut a=stock::Refused::default();
        let mut b=adapted::Refused::default();
        let mut later=Vec::new();
        for pos in 0..(3+next(7)) {
            let mut e=error(["syntax","type-error",""][next(3)],["","a","b"][next(3)],next(2) as u32);
            let choice=if i<225 && pos<2 {
                e=error("syntax","same",0);
                if pos==0 {i%15} else {i/15}
            } else {next(15)};
            e.file=samples.get(choice).map(|p|Box::<Path>::from(Path::new(OsStr::from_bytes(p))));
            if pos<2 {a.errors.push(e)} else {later.push(e)}
        }
        b.errors=a.errors.clone();
        let left=a.join::<()>(Err(later.clone())).unwrap_err();
        let right=b.join::<()>(Err(later)).unwrap_err();
        assert_eq!(left,right,"join {i}");
        for (a,b) in left.iter().zip(&right){
            assert_eq!(a.file.as_ref().map(|p|p.as_os_str()),b.file.as_ref().map(|p|p.as_os_str()));
        }
    }
    println!("{trials} joins");
}
