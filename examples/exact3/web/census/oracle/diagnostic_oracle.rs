use crate::census_native as k;
use crate::census_issue as bridge;

fn issue_sample(index: u32) {
    let mut original=Census::default();
    let message="a\n\"quoted\" β";
    let site="node:4294967295";
    original.refuse(site,message);
    let saved=original.refusals.values().next().unwrap();
    let mut buf=[0;32];
    let n=k::web_census_unmapped(true,index,&mut buf).unwrap();
    let owner=std::str::from_utf8(&buf[..usize::try_from(n).unwrap()]).unwrap();
    assert_eq!(owner,site);
    let bytes=bridge::issue(0,message,"");
    let actual=bridge::update(bytes,Some(owner),None,false);
    assert_eq!(actual,serde_json::to_vec(saved).unwrap());
}

// Each negative run changes just one generated wrapper. The oracle above
// compares content with an independent Rust result, including all fields.
fn diagnostic_controls() {
    issue_sample(u32::MAX);
    let mut rejected=0;
    for name in k::PROBES {
        for fault in [1,2] {
            k::fault(name,fault);
            let failed=std::panic::catch_unwind(|| issue_sample(u32::MAX)).is_err();
            k::fault(name,0);
            assert!(failed,"unchecked result from {name}, fault {fault}");
            rejected+=1;
        }
    }
    issue_sample(u32::MAX);
    println!("diagnostic_controls {rejected}");
}

fn generated_diagnostics() {
    diagnostic_controls();
    let mut buf=[0;32];
    let mut state=0x91ca53f0u32;
    let mut count=0;
    let mut nodes=vec![0;4096];
    let mut pool=vec![0;4096];
    let mut output=vec![0;4096];
    let mut value=vec![0;1024];
    for i in 0..1_000_000u32 {
        state=state.wrapping_mul(1664525).wrapping_add(1013904223);
        let id=if i==0 {u32::MAX} else {state};
        let known=i%5!=0;
        let name=if known {format!("node:{id}")} else {"node".to_owned()};
        let n=k::web_census_unmapped(known,id,&mut buf).unwrap();
        assert_eq!(&buf[..n as usize],name.as_bytes(),"{i}: {id}");
        let special=["","\n","\\","\"","ß水","\0","\t","\r","🦀","\u{001f}"][(i%10) as usize];
        let word=if i%29==0 {String::new()} else {format!("{special}{state}{special}")};
        let mut original=Census::default();
        original.refuse(&word,&name);
        let mut expected=original.refusals.into_values().next().unwrap();
        let actual=expected.actual.take().unwrap();
        let raw=bridge::issue(0,&name,"");
        assert_eq!(raw,serde_json::to_vec(&expected).unwrap(),"{i}: {word:?}");
        let range=exact_diag::Range::in_text(&word,&word,id as usize,(id>>24) as usize);
        let location=serde_json::to_vec(&range).unwrap();
        let code=k::web_census_change(i%3,actual.as_bytes(),true,&location,true,&mut value).unwrap();
        assert!(code>0,"{i}: {word:?}");
        let used=k::web_census_apply((code>>32) as u32,&raw,&value[..code as u32 as usize],
            &mut nodes,&mut pool,&mut output).unwrap();
        match i%3 {
            0=>expected.range=Some(range),
            1=>expected.actual=Some(actual),
            _=>expected.fixes.push(exact_diag::Fix::command(
                "Move style values out of `app.ts`/resources into a Contract `derive` with literal arms or theme tokens",
                exact_diag::Applicability::None,["exact","--static-web","build","APP","--out","DIRECTORY"])),
        }
        assert!(used<=output.len() as u64,"{i}: {used} {word:?}");
        assert_eq!(&output[..used as usize],serde_json::to_vec(&expected).unwrap(),"{i}: {word:?}");
        if i%4096==0 {
            assert_eq!(k::web_census_apply(33,&raw,b"\"x\"",&mut [],&mut pool,&mut output).unwrap(),u64::MAX);
            assert_eq!(k::web_census_apply(33,&raw,b"\"x\"",&mut nodes,&mut pool,&mut []).unwrap(),u64::MAX);
            assert_eq!(k::web_census_apply(33,&raw,b"\xff",&mut nodes,&mut pool,&mut output).unwrap(),1<<32);
        }
        count+=1;
    }
    for entry in ["issue","change","apply","unmapped"] {
        println!("census_generated {entry} {count}");
    }
}
