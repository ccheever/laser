use crate::census_native as k;
use crate::census_issue as bridge;

fn issue_sample(index: u32) {
    admission_sample(index,1,"a\nβ");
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
    let max = u32::MAX as usize;
    for size in [0, 1, max / 2, max / 2 + 1, max - 1, max] {
        assert_eq!(bridge::capacity(size), size);
        assert_eq!(bridge::capacity(size*2), if size > max/2 {max} else {size*2});
    }
    println!("diagnostic_capacity ok");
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
        admission_sample(id,i,&word);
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
    for entry in ["issue","change","apply","unmapped","active_message","hatch_message","compiler","account_location"] {
        println!("census_generated {entry} {count}");
    }
}

fn admission_sample(site:u32,i:u32,word:&str) {
    let mut dst=[0;2048];
    let mut name=[0;128];
    let mut row=[0;4];
    let n=k::web_census_active_message(site,&mut dst).unwrap();
    assert_eq!(&dst[..n as usize],format!("Node {site} is an active site inside a repeated region").as_bytes(),"{i}");
    let quoted=format!("{word:?}");
    let n=k::web_census_hatch_message(quoted.as_bytes(),word.as_bytes(),&mut dst).unwrap();
    assert_eq!(&dst[..n as usize],format!("Hatch {quoted} declares adapters for {word}; the static web publisher has no web adapter").as_bytes(),"{i}");
    let line=i%4;
    let col=if i%97==0 {u32::MAX} else {site%9};
    let stop=site%13;
    let base=word.split_inclusive('\n').take(line.saturating_sub(1) as usize).map(str::len).sum::<usize>();
    let expected=exact_diag::Range::in_text("a.contract",word,
        base+col.saturating_sub(1) as usize,base+stop.saturating_sub(1) as usize);
    let read=i%7!=0;
    let n=k::web_census_account_location(b"/app",b"/app/a.contract",word.as_bytes(),read,line,col,stop,&mut row,&mut name).unwrap();
    if read {
        assert_eq!(n,10,"{i}: {word:?}");
        assert_eq!(&name[..n as usize],expected.file.as_bytes(),"{i}");
        assert_eq!(row,[expected.start as u64,expected.end as u64,expected.line as u64,expected.column as u64],"{i}: {word:?}");
    } else { assert_eq!(n,-4,"{i}"); }
    let mut original=crate::diagnostic::refusal(crate::diagnostic::INPUT,word,"Repair the Contract source at the compiler's range");
    original.range=read.then_some(expected);
    let n=k::web_census_compiler(b"lower",b"source",word.as_bytes(),b"/app",b"/app/a.contract",word.as_bytes(),read,line,col,stop,&mut name,&mut dst).unwrap();
    assert_eq!(&dst[..n as usize],serde_json::to_vec(&original).unwrap(),"{i}: {word:?}");
    if i%256==0 {
        assert_eq!(k::web_census_compiler(b"lower",b"id",b"\xff",b"",b"f",b"",false,1,1,1,&mut name,&mut dst).unwrap(),-2);
        assert_eq!(k::web_census_account_location(b"",b"f",b"\xff",true,1,1,1,&mut row,&mut name).unwrap(),-4);
        assert_eq!(k::web_census_hatch_message(b"x",b"\xff",&mut dst).unwrap(),-2);
    }
}
