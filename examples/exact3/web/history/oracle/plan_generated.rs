// Run beside the unmodified private Rust predicates in the scratch tree.
// K is called only after the reference has assembled the expected answer.
extern crate history_bindings;
use self::history_bindings::ffi;
fn compare_plan(i:u32,name:&str,input:&Input,expected:&[u8],
    writer:fn(&[u32],&[u8],&mut [u8])->Result<i64,ffi::LaserError>){
    let mut buf=[0xa5u8;256];
    let n=expected.len();
    let got=writer(&input.m,&input.data,&mut buf[..n]);
    assert!(got==Ok(n as i64) && &buf[..n]==expected,
        "{name} case {i} {:?} {:?}: {got:?} {:?} vs {expected:?}",input.m,input.data,&buf[..n]);
    if n>0 && i%127==0 {
        assert_eq!(writer(&input.m,&input.data,&mut buf[..n-1]),Ok(-1),
            "{name} case {i} {:?} {:?}",input.m,input.data);
    }
}
#[test]
fn history_generated(){
    let seed=0xa850bf29u32;
    let mut state=seed;
    let mut next=||{state^=state<<13;state^=state>>17;state^=state<<5;state};
    let mut site=Site::new();
    let id=site.raw.slots.iter().position(|s|site.raw.str(s.name)=="label").unwrap();
    let mut widths=0;
    let mut modals=[0u32;2];
    let mut masks=[0u32;8];
    let mut refused=0;
    let mut count=0;
    let mut owner_mask=[0u32;4];
    let mut settings_ok=[0u32;4];
    let mut persisted=0;
    for i in 0..1_000_000u32 {
        let mut width=match next()%16 {
            0=>char::from((next()&255) as u8).to_string(),
            1=>["NaN","-inf","+INFINITY","1.e","+.","placeholder","none","5e-324","-0","1e309","1e-330",""][next() as usize%12].into(),
            2=>format!("\t+{}e-{}\r",next(),next()%360),
            3=>format!("\u{3000}.{}\u{a0}",next()),
            4=>format!("{}{}e+{}",next(),next(),next()%330),
            5=>format!("{}.",next()),
            6=>format!("0.{}1e{}","0".repeat((next()%900)as usize),next()%999),
            7=>format!("{}λ",next()),
            _=>format!("{}.{}e{}",next(),next(),next() as i32%400),
        };
        if i%67==0{width.push('\0');}
        let presentation=["modal","modal","sheet","fullscreen","modal ","","MODAL","λ"][next() as usize%8];
        let mask=next()%8;
        let (input,want)=site.row(mask,&width,presentation);
        masks[mask as usize]+=1;
        assert_eq!(&input.m[..3],&[mask&1,mask>>1&1,mask>>2]);
        widths+=(want[6..]!=[0;8]) as u32;
        if want[2]!=0 {modals[want[0] as usize]+=1;}
        compare_plan(i,"split_site",&input,&want,ffi::web_split_site);

        let flags=next()%4;
        owner_mask[flags as usize]+=1;
        with_slot(&mut site.raw,id,flags);
        let plan=Plan::new(&site.raw);
        let ns=match next()%9 {
            0=>String::new(),1=>"x/".into(),2=>"α".into(),_=>format!("N_{}-.",next())
        };
        let name=if next()%4==0{"missing"}else{"label"};
        let key=match next()%7{
            0=>String::new(),1=>"exact:settings".into(),2=>"exact:settings:".into(),
            3=>"exact:settings:next".into(),_=>format!("λ{}",next())
        };
        let (input,answer)=settings_row(&plan,&ns,name,&key);
        refused+=(!answer.is_empty()) as u32;
        settings_ok[flags as usize]+=answer.is_empty() as u32;
        compare_plan(i,"settings_read",&input,answer.as_bytes(),ffi::web_settings_read);

        let census=crate::census::Census::default();
        let mut reached=Vec::new();
        for _ in 0..next()%10 {reached.push(next()%plan.slots.len() as u32);}
        let slots=persistence::eligible_slots(&plan,&census,&reached);
        let mut expected=vec![persistence::has_persisted_slots(&plan) as u8];
        expected.extend(reached.iter().enumerate().map(|(k,s)|slots.contains(&(k,*s)) as u8));
        persisted+=(!slots.is_empty()) as u32;
        compare_plan(i,"persist_slots",&Input::persisted(&plan,&census,&reached),&expected,ffi::web_persist_slots);
        count+=1;
    }
    assert!(widths>0 && modals.iter().all(|&n|n>0) && masks.iter().all(|&n|n>0));
    assert!(owner_mask.iter().all(|&n|n>0) && settings_ok[1]>0 && settings_ok[3]==0 && persisted>0);
    let summary=json!({"seed":seed,"per_entry":count,"entries":["split_site","settings_read","persist_slots"],
        "valid_widths":widths,"modals_by_pane":modals,"site_masks":masks,"slot_flags":owner_mask,
        "settings_refused":refused,"settings_ok_by_flags":settings_ok,"eligible_cases":persisted});
    std::fs::write(std::env::var_os("HISTORY_PLAN_RESULT").unwrap(),summary.to_string()).unwrap();
}
