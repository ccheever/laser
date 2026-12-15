// A generator for completed loader loans. Use the exact two Rust
// expressions in forma_gen::run, with controlled filesystem observations.
struct Seen(bool);
impl Seen { fn exists(&self) -> bool { self.0 } }
struct Loaded { packages: Vec<()> }

fn path_answer(bits: u32, packages: bool) -> String {
    let params = Loaded { packages: vec![(); packages as usize] };
    if bits & 8 != 0 {
        let path = Seen(bits & 16 != 0);
        let picked = Err::<String, ()>(()) /*GEN_READ*/;
        return picked.map(|text| format!("S{text}")).unwrap_or("R".into());
    }
    let root = Path::new("root");
    let contract = root.join("app.contract");
    let app = match bits & 6 {
        2 => root,
        4 => contract.as_path(),
        _ => Path::new("elsewhere"),
    };
    let design = (bits & 1 != 0).then(|| PathBuf::from("specified"));
    let selected = /*GEN_PATH*/;
    match selected {
        None => "E".into(),
        Some(p) if p == Path::new("specified") => "P".into(),
        Some(p) => format!("F{}", p.file_name().unwrap().to_str().unwrap()),
    }
}

fn check_loan(key: &str, data: &[u8], expected: &[u8], emit: bool,
              operation: fn(&[u8], &mut [u8]) -> Result<i64,ffi::LaserError>) {
    let mut dst = [0; 512];
    let n = operation(data, &mut dst).unwrap_or_else(|err| panic!("{key} {data:?} {err:?}"));
    assert_eq!(n,expected.len() as i64,"{key} {data:?}");
    assert_eq!(&dst[..n as usize],expected,"{key} {data:?}");
    if emit {
        print!("{key} ");
        for b in data { print!("{b:02x}"); }
        print!(" ");
        for b in expected { print!("{b:02x}"); }
        println!();
    }
}

fn path_cases(emit: bool) {
    let mut seed=0x1e29d3c7u32;
    let mut draw=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed>>4};
    let mut count=0;
    for i in 0..if emit {64} else {1_000_000} {
        let id=if i%2==0 {u32::MAX-1} else {draw()};
        let mut bits=if emit {i%16} else {draw()%32};
        if bits&6==6 {bits=bits&!6|16|8;}
        let status=if emit { [0,0,2,3][(i/16) as usize] } else {draw()%4};
        let pkg=if emit { ((i/16!=0) as u32)*7 } else { draw()%4 };
        let mut words=vec![id,bits];
        for (path,st,packages) in [(id,0,1-pkg.min(1)),(id^2,1,0),(id,status,pkg)] {
            words.extend([path,st,draw(),draw(),draw(),draw(),draw(),packages,draw()%2,draw()]);
        }
        let data=words.into_iter().flat_map(u32::to_le_bytes).collect::<Vec<_>>();
        let expected=path_answer(bits,status==0 && pkg!=0);
        check_loan("fe_gen_design",&data,expected.as_bytes(),emit,ffi::cli_fe_gen_design);
        count+=1;
    }
    if !emit {println!("{count} app parameter and design choices");}
}
