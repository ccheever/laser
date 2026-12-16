use std::{cell::RefCell,collections::BTreeSet,str};
use serde_json::{json,Value};
include!("abi/typography.rs");
include!("checks.inc");
use ffi::*;

struct Seed(u64);
impl Seed {
    fn next(&mut self)->u64 {
        self.0 ^= self.0<<13;
        self.0 ^= self.0>>7;
        self.0 ^= self.0<<17;
        self.0
    }
    fn text(&mut self)->Vec<u8> {
        let parts:&[&[u8]]=&[b"",b"{}",b"\0",b"\t\r\n",b"a","é👋🏽".as_bytes(),
            b"aab",b"\xff",b"\xed\xa0\x80",b"{[\n\"a\"]}",b"\xc0\x80",b"\xf0\x90",b"\x7f",b"\x01"];
        let mut s=vec![];
        for _ in 0..self.next()%7 {s.extend_from_slice(parts[self.next() as usize%parts.len()]);}
        if self.next()%8==0 {s.push(self.next().to_le_bytes()[0]);}
        s
    }
    fn number(&mut self)->Value {
        let x=match self.next()%14 {
            0=>return Value::Null,1=>0.,2=>-0.,3=>1e-6,4=>1e-6_f64.next_down(),
            5=>WIDTH_TOLERANCE,6=>WIDTH_TOLERANCE.next_up(),7=>f64::MAX,
            8=>f64::from_bits(self.next()),9=>-WIDTH_TOLERANCE,
            _=>(self.next()%512) as f64/64.
        };
        json!(x)
    }
}

fn strings(r:&mut Seed,id:usize) {
    let mut src=r.text();
    if id%4096==0 {src=vec![b'a';4096];}
    let needle=match id%5 {0=>src.clone(),1=>vec![],2=>b"a".to_vec(),_=>r.text()};
    let replace=if id%3==0 {b"x".to_vec()}else{r.text()};
    let valid=str::from_utf8(&src).ok().zip(str::from_utf8(&needle).ok());
    let found=valid.is_some_and(|(s,n)|s.contains(n));
    assert_eq!(at_typography_matches(&src,&needle).unwrap(),found,"matches {id} {src:?} {needle:?}");
    let first=id%2==0;
    let answer=if needle.is_empty(){Err(-1)}else if let Some(((s,n),v))=valid.zip(str::from_utf8(&replace).ok()) {
        if found {Ok(s.replacen(n,v,if first {1}else{usize::MAX}))}else{Err(-1)}
    }else{Err(-3)};
    let len=answer.as_ref().map_or(10,|s|s.len());
    let cap=match id%3 {0=>len.saturating_sub(1),1=>len,_=>len+1};
    let mut dst=vec![73;cap+1];
    let mut want=dst.clone();
    let status=match answer {Err(code)=>code, Ok(s) if s.len()>cap=>-2,Ok(s)=>{
        want[..s.len()].copy_from_slice(s.as_bytes());i64::try_from(s.len()).unwrap()
    }};
    let actual=at_typography_edit(&src,&needle,&replace,first,&mut dst[..cap]).unwrap();
    assert_eq!((actual,dst),(status,want),"edit {id} {src:?} {needle:?} {replace:?} {first} {cap}");

    let idx=if id%97==0 {u32::MAX}else{u32::try_from(r.next()%26).unwrap()};
    let (success,marker,flags)=PROBES.get(idx as usize).copied().unwrap_or((false,b"",b""));
    let mut msg=src.clone();
    if id%4!=0 {msg.extend_from_slice(marker);}
    if id%7==0 {msg.truncate(msg.len().saturating_sub(1));}
    let ok=if id%5==0 {!success}else{success};
    let expected=idx<23 && ok==success && str::from_utf8(&msg).is_ok_and(|s|if idx==11 {
        s.contains("exit status: 2") && s.contains("FAIL: height mismatch")
    }else{s.contains(str::from_utf8(marker).unwrap())});
    assert_eq!(at_typography_probe(idx,ok,&msg).unwrap(),expected,"probe {id} {idx} {ok} {msg:?}");
    src.push(0);
    let args=[flags,&src,b"-o\0",&replace,b"\0"].concat();
    let cap=match id%4 {0=>0,1=>args.len()-1,2=>args.len(),_=>args.len()+1};
    let mut dst=vec![51;cap+1];
    let mut want=dst.clone();
    let expected=if idx>=23 || cap<args.len(){u32::MAX}else{
        want[..args.len()].copy_from_slice(&args);u32::try_from(args.len()).unwrap()
    };
    let n=at_typography_swift(idx,&src,&replace,&mut dst[..cap]).unwrap();
    assert_eq!((n,dst),(expected,want),"swift {id} {idx} {src:?} {replace:?} {cap}");
}

fn readbacks(r:&mut Seed,id:usize,row:&mut Value) {
    const LABELS:[&str;8]=["kernelHeight","labelHeight","frameHeight","kernelBaseline","labelBaseline","lineCount","baselines","pixels"];
    const PAIRS:[&str;12]=["kernelHeight","expectedHeight","labelHeight","expectedHeight","frameHeight","expectedFrameHeight",
        "kernelBaseline","expectedBaseline","labelBaseline","expectedBaseline","lineCount","expectedLineCount"];
    for field in PAIRS {row[field]=r.number();}
    for pair in PAIRS.chunks_exact(2) {if r.next()&1==0 {row[pair[0]]=row[pair[1]].clone();}}
    for (a,b) in [("baselines","expectedBaselines"),("pixels","expectedPixels"),("numberOfLines","expectedNumberOfLines"),("lineBreakMode","expectedLineBreakMode")] {
        let value=match r.next()%5 {0=>Value::Null,1=>json!([r.number(),[r.number()]]),2=>json!({"k":r.number()}),
            3=>json!(String::from_utf8_lossy(&r.text())),_=>r.number()};
        row[a]=value.clone();row[b]=if r.next()%3==0 {r.number()} else {value};
    }
    let got=at_typography_geometry(&doubles(row,&PAIRS),&exact(&row["baselines"]),&exact(&row["expectedBaselines"]),
        &exact(&row["pixels"]),&exact(&row["expectedPixels"])).unwrap();
    assert_eq!(got,mask(&geometry(row),&LABELS),"geometry {id} {row}");
    let lines=usize::try_from(r.next()%5).unwrap();
    row["inkLineCount"]=if id%2==0 {json!(lines)} else {r.number()};
    let got=at_typography_paragraph(u64::try_from(lines).unwrap(),row["inkLineCount"].as_u64().unwrap_or(u64::MAX),
        &exact(&row["numberOfLines"]),&exact(&row["expectedNumberOfLines"]),&exact(&row["lineBreakMode"]),&exact(&row["expectedLineBreakMode"])).unwrap();
    assert_eq!(got,mask(&paragraph(row,lines),&["inkLineCount","numberOfLines","lineBreakMode"]),"paragraph {id} {row}");
    const SPACE:[&str;5]=["kern","expectedKern","labelTrackingDelta","kernelTrackingDelta","expectedTrackingDelta"];
    for field in SPACE {row[field]=r.number();}
    let sizes=RefCell::new(BTreeSet::new());
    assert_eq!(at_typography_spacing(&doubles(row,&SPACE)).unwrap(),mask(&spacing(row,&sizes),
        &["kerning","browser-tracking labelTrackingDelta","browser-tracking kernelTrackingDelta"]),"spacing {id} {row}");
    const FLAGS:[&str;8]=["italic","expectedItalic","numeric","expectedNumeric","underline","expectedUnderline","strike","expectedStrike"];
    let mut tags=[0u8;8];
    for (i,field) in FLAGS.iter().enumerate() {
        tags[i]=u8::try_from(r.next()%3).unwrap();
        row[*field]=match tags[i]{0=>Value::Null,1=>json!(false),_=>json!(true)};
    }
    row["fontSize"]=r.number();row["expectedFontSize"]=r.number();
    let mut digits=vec![json!(1.);if id%4==0 {id%13}else{10}];
    if !digits.is_empty() && id%3!=0 {let i=id%digits.len();digits[i]=r.number();}
    let advances:Vec<u8>=digits.iter().flat_map(|v|v.as_f64().unwrap_or(f64::NAN).to_le_bytes()).collect();
    row["digitAdvances"]=Value::Array(digits);
    let got=at_typography_ink(&tags,&doubles(row,&["fontSize","expectedFontSize"]),&advances).unwrap();
    assert_eq!(got,mask(&ink(row,&sizes),&["italic","numeric","underline","strike","font-size","numeric-advances"]),"ink {id} {row}");
    let mut packed=vec![];
    for _ in 0..r.next()%8 {
        let dynamic=r.next()%4!=0;
        let size=r.number().as_f64();
        if dynamic && let Some(s)=size {sizes.borrow_mut().insert((s*64.) as u32);}
        packed.push(u8::from(dynamic)+2*u8::from(size.is_some()));
        packed.extend(size.unwrap_or_default().to_le_bytes());
    }
    let mut expected=sizes.borrow().len()==2;
    if id%11==0 {packed.push(0);expected=false;}
    if id%13==0 && packed.len()>=9 {packed[0]=4+u8::try_from(id%252).unwrap();expected=false;}
    assert_eq!(at_typography_two_sizes(&packed).unwrap(),expected,"sizes {id} {packed:?}");
}

fn main(){
    let seed=0x14c6a63b;
    let mut r=Seed(seed);
    let mut row=json!({});
    let mut n=0;
    for id in 0..1_000_000 {
        strings(&mut r,id);
        readbacks(&mut r,id,&mut row);
        n+=1;
    }
    println!("{}",json!({"seed":seed,"compared":{"matches":n,"edit":n,"probe":n,"swift":n,"geometry":n,
        "paragraph":n,"spacing":n,"ink":n,"two_sizes":n}}));
}
