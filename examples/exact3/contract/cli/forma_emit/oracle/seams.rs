// A generator for completed loader loans. Use the exact two Rust
// expressions in forma_gen::run, with controlled filesystem observations.
struct Seen(bool);
impl Seen { fn is_file(&self) -> bool { self.0 } fn exists(&self) -> bool { self.0 } }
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

struct AppLoans {
    tokens: Vec<()>,
    packages: Vec<()>,
    failed: bool,
}

fn turn_answer(first: usize, mut tokens: Vec<Token>, said: Vec<Refusal>) -> String {
    let block=first..first+tokens.len();
    let mut refused=Vec::new();
    /*RETRY*/
    let done=/*DONE*/;
    /*RETAIN*/
    let mut bytes=String::from(if done {"A"} else {"R"});
    let mut append=|tag:u8, name:&str,value:&str| {
        bytes.push(tag as char);
        bytes.push_str(&fe::width(name.len()));
        bytes.push_str(&fe::width(value.len()));
        bytes.push_str(name);
        bytes.push_str(value);
    };
    for (name,why) in refused {append(4,&name,&why);}
    for shown in outside {append(5,&shown,"");}
    for token in tokens {
        append((token.note.is_some() as u8)+2*token.fixed as u8,&token.name,&token.value);
    }
    bytes
}

fn turn_cases(emit:bool) {
    let mut seed=0xc5174e2u32;
    let mut draw=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed>>9};
    let mut count=0;
    for i in 0..if emit {64} else {1_000_000} {
        let bits=if emit {i} else {draw()};
        let path=Seen(bits&1!=0);
        let app=AppLoans{
            tokens:vec![();usize::from(bits&2!=0 && bits&8==0)],
            packages:vec![();usize::from(bits&4!=0 && bits&8==0)],
            failed:bits&8!=0,
        };
        /*WHOLE*/
        let use_overlay=/*OVERLAY*/;
        let mut header=[
            1u32,if app.failed{3}else{0},app.tokens.len() as u32,0,0,0,0,
            app.packages.len() as u32,0,0,path.exists() as u32,0,
        ].into_iter().flat_map(u32::to_le_bytes).collect::<Vec<_>>();
        let route=if use_overlay{b'O'}else{b'I'};
        let answer=[route,11,34,1,1,0];
        let mut start=header.clone();
        start[40]=2;
        let initial: &[u8]=if whole {b"M"} else {&answer};
        check_loan("fe_css_turn",&start,initial,emit,ffi::cli_fe_css_turn);
        check_loan("fe_css_turn",&header,&answer,emit,ffi::cli_fe_css_turn);
        let reply=[11,34,1,route];
        if bits&16!=0 {header[44]=12;} else {header[44..].copy_from_slice(&reply);}
        if i%16==0 {
            let mut error=header.clone();
            error[44..].copy_from_slice(&reply);
            let message=if i%32==0 {"no directory"} else {""};
            error.extend(packet(0,0,&[message]));
            check_loan("fe_css_turn",&error,format!("E{message}").as_bytes(),emit,ffi::cli_fe_css_turn);
        }
        let first=if i%19==0 {u32::MAX as usize-5} else {1+(draw()%91) as usize};
        let tokens=(0..draw()%4).map(|j|Token{
            name:["ink","ß","c"][j as usize].into(),
            value:["a","var(--b)","#ccc"][j as usize].into(),
            note:(draw()&1!=0).then_some("its fallback dropped: a token is never undefined"),
            fixed:draw()&1!=0,
        }).collect::<Vec<_>>();
        let said=(0..draw()%6).map(|j|Refusal{
            line:match draw()%7{0=>None,1=>Some(first-1),k=>Some(first+((k-2)%4) as usize)},
            id:if draw()&1!=0{"forma-scheme-fixed"}else{"forma-bad"}.into(),
            message:format!("why {j}"),
            shown:format!("other {j}"),
        }).collect::<Vec<_>>();
        let mut data=refusal_fields(header,first,&tokens,&said);
        let expected=turn_answer(first,tokens,said);
        check_loan("fe_css_turn",&data,expected.as_bytes(),emit,ffi::cli_fe_css_turn);
        if !emit {
            // Completion identity is a transport invariant. A changed stage,
            // operation, sequence or producer cannot settle this request.
            data[44..48].copy_from_slice(&reply);
            let slot=44+i as usize%4;
            let delta=1+(i/4%255) as u8;
            data[slot]^=delta;
            let mut dst=[0;512];
            assert_eq!(ffi::cli_fe_css_turn(&data,&mut dst).unwrap(),-2,
                       "accepted stale completion {data:?}");
        }
        count+=1;
    }
    if !emit {println!("{count} metadata requests, {count} CSS selection and {count} retry comparisons, {count} stale replies refused");}
}
