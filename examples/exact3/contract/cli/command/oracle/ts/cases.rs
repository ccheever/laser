#[path="abi/ts.rs"]
mod k;
mod build;

fn compare(parts: u32, hex: &str) -> Result<Vec<u8>,String> {
    let mut dst = vec![0;hex.len()/2];
    let mut err=[0;256];
    let mut size=[0];
    let n = k::cli_command_ts_build(parts,hex.as_bytes(),&mut dst,&mut err,&mut size).unwrap();
    let actual = if n==-2 {
        Err(String::from_utf8(err[..size[0] as usize].to_vec()).unwrap())
    } else {
        assert!(n>=0);
        dst.truncate(n as usize);
        Ok(dst)
    };
    let expected=build::ts::observe(parts,hex);
    assert_eq!(expected,actual,"{parts} {hex:?}");
    expected
}

fn main() {
    let cases: Vec<(u32,String)>=serde_json::from_str(include_str!("ts.json")).unwrap();
    if std::env::args().len()==1 {
        for (parts,hex) in cases {
            let answer=compare(parts,&hex);
            println!("{}",serde_json::json!([parts,hex,answer]));
        }
        return;
    }
    let mut seed=0x78ac135u64;
    let mut pick=|n:u32|{
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed>>32) as u32 % n
    };
    let mut total=0;
    let mut success=0;
    for i in 0..1_000_000 {
        let count=if i%4==0 {pick(7)} else {3};
        let mut data=match i%5 {
            0=>String::new(),
            1=>format!("49424330{:04x}",pick(65536)),
            _=>"494243300200".into(),
        };
        for _ in 0..pick(10) {
            if pick(4)==0 {data.push(char::from(pick(256) as u8));}
            else {use std::fmt::Write; write!(data,"{:02X}",pick(256)).unwrap();}
        }
        if compare(count,&data).is_ok() {success+=1;}
        total+=1;
    }
    println!("{total} cases {success} accepted");
}
