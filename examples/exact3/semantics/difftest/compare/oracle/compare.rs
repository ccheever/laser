use original::Verdict;
static SKIP:std::sync::OnceLock<usize>=std::sync::OnceLock::new();
static CAPTURED:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);

fn hex(text:&str)->String {
    text.as_bytes().iter().map(|b|format!("{b:02x}")).collect()
}
fn pack(lines:&[String])->String {
    lines.iter().map(|l|format!(":{}",hex(l))).collect()
}
fn compare(r:Vec<String>,l:Vec<String>)->Verdict {
    case(&r,&l,true);
    CAPTURED.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
    original::compare(r,l)
}
fn case(r:&[String],l:&[String],emit:bool) {
    let want=original::compare(r.to_vec(),l.to_vec());
    let got=adapted::compare(r.to_vec(),l.to_vec());
    match (&want,&got) {
        (Verdict::Agree,Verdict::Agree)=>{},
        (Verdict::Unsupported(a),Verdict::Unsupported(b))=>assert_eq!(a,b),
        (Verdict::Diverge{at:a,rust:b,lean:c,lean_raw:d},
         Verdict::Diverge{at:e,rust:f,lean:g,lean_raw:h})=>assert_eq!((a,b,c,d),(e,f,g,h)),
        _=>panic!("verdict mismatch {r:?} {l:?} {want:?} {got:?}"),
    }
    let chunks=original::chunks(r);
    assert_eq!(chunks,adapted::chunks(r));
    for at in 0..=r.len() {assert_eq!(original::omitted_at(r,at),adapted::omitted_at(r,at))}
    if emit {
        let starts=chunks.iter().map(|s|format!("{:02x}",(s.as_ptr() as usize-r.as_ptr() as usize)/std::mem::size_of::<String>())).collect::<String>();
        let omitted=(0..=r.len()).map(|i|if original::omitted_at(r,i){'1'}else{'0'}).collect::<String>();
        let (tag,at,reason,flat)=match want {
            Verdict::Agree=>(0,0,String::new(),vec![]),
            Verdict::Unsupported(s)=>(5,0,s,vec![]),
            Verdict::Diverge{at,lean,..}=>(3,at,String::new(),lean),
            _=>unreachable!(),
        };
        println!("C\t{}\t{}\t{tag}\t{at}\t{}\t{}\t{starts}\t{omitted}",pack(r),pack(l),hex(&reason),pack(&flat));
    }
}

fn next(seed:&mut u64,n:usize)->usize {
    *seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*seed>>32) as usize % n
}
fn main(){
    let rounds=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    if let Some(i)=std::env::args().nth(2) {SKIP.set(i.parse().unwrap()).unwrap();}
    let mut seed=1090;
    for (a,b) in [("== step","== step"),("a\r\n# hidden\nb\r","a\nb"),("","\n"),("é","é\r\n"),
                   ("a\n# not\n# trap trapped CallLimit","b"),("a\r","a"),("a\n","a\n"),
                   ("# trapped CallLimit\na\n# StringTooLong","x"),("a\n# QueueFull","b"),
                   ("== boot\n# Trap(CallDepth)","== boot\ntrace disagrees")] {
        case(&[a.into()],&[b.into()],true);
    }
    case(&["== step".into(),observe::OMITTED_COMMIT.into()],&[],true);
    case(&["== step".into(),observe::MODULE_MOVED.into()],
         &["# refused: the oracle has no answer".into(),"mismatch".into()],true);
    examples::run();
    let words=["","\r","\n","== boot","== land","outcome ok","outcome refused","a","b","\n\n",
               "trace disagrees","a\r\n# unsupported text\nb","# unsupported world","# supported",
               "# refused: the oracle has no answer","# note","ran handler a#123 ok","slot a#0 0",
               observe::MODULE_MOVED,observe::OMITTED_COMMIT,"# binding x trapped Trap(CallLimit)",
               "# Trap(IterationLimit)","# Instance(Trap(CallDepth))","# HandlerArguments { x, error: ValueTooLarge }",
               "# ValueTooDeep","# StringTooLong","# TimerFireLimit","# QueueFull",
               "# trapped CallDepth","é\r\n","前\n# missing\n","\0","\r\n","##","\n# a\n"];
    let projects=["slot a#0 value","slot x value#3","slot #","slot ","ran handler name#12 yes","ran handler x# ",
                  "ran handler #90 hi","ran handler x#b no","ran handler name#2","ran handler a#2#3 e",
                  "ran handler a0 ok","ran handler a#ü e","ran handler p#0 now","é",""];
    for i in 0..rounds {
        let mut line=projects[i%projects.len()].to_owned();
        if i>=projects.len() {
            line.push_str(words[next(&mut seed,words.len())]);
            let p=next(&mut seed,line.len()+1);
            if line.is_char_boundary(p) {line.insert_str(p,["#","9","\r","é"," "][i%5])}
        }
        let projected=original::strip_lifted_component_lines(vec![line.clone()]);
        assert_eq!(projected,adapted::strip_lifted_component_lines(vec![line.clone()]));
        let hash=original::seed_of(&line);
        assert_eq!(hash,adapted::seed_of(&line));
        if i<projects.len()+7 {println!("P\t{}\t{hash}\tv{}",hex(&line),pack(&projected));}
        let mut make=|n| (0..n).map(|_|words[next(&mut seed,words.len())].to_string()).collect::<Vec<_>>();
        let mut r=make(i%7);
        let mut l=make(i/7%8);
        if i%2==0 {
            let prefix=make(i/9%4);
            r.splice(0..0,prefix.clone());
            l.splice(0..0,prefix);
        }
        if i%5==1 {l=r.clone();}
        if i%3==0 { r.insert(0,"== boot".into()); }
        case(&r,&l,i<28);
    }
    eprintln!("captured {}",CAPTURED.load(std::sync::atomic::Ordering::Relaxed));
}
