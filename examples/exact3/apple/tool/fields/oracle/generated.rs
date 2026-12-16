#[path="abi/fields.rs"]
mod k;
use k::ffi::{at_fields_symbols,at_fields_swift,at_fields_xctest};

fn main() {
    let parts:&[&[u8]]=&[b"\n",b"\r",b"\r\n",b"\0",b"",b"UIKIT FIELD ",b"UIKIT FIELD",
        b"field.window === window",b"endEditing(false)",b"SceneSlider",b"UISlider",
        b"SceneSelect",b"KeyboardHost",b"\xff",b"\xed\xa0\x80","𝒳é".as_bytes(),b"\t"];
    let mut state=0x5199_0003_0a11_u64;
    let mut next=||{state^=state<<13;state^=state>>7;state^=state<<17;state as usize};
    let mut counts=[0u32;8];
    for i in 0..1_000_000 {
        let mut input=Vec::new();
        for _ in 0..next()%10 {input.extend_from_slice(parts[next()%parts.len()]);}
        if i%7==0 {input.push((i/7) as u8);}
        if i%4096==0 {input.resize(8192, b'X');}
        let mut dst=vec![0xa5;input.len()+64];
        let mut job=[6,0];
        let n=at_fields_xctest(&mut job,0,b"",b"",b"",b"",b"",&input,&mut dst).unwrap();
        let valid=std::str::from_utf8(&input).ok();
        if let Some(text)=valid {
            let expected:String=text.lines().filter(|s|s.contains("UIKIT FIELD ")).map(|s|format!("{s}\n")).collect();
            assert_eq!((n,job),(expected.len() as i64,[7,0]),"{i}: {input:?}");
            assert_eq!(&dst[..n as usize],expected.as_bytes(),"{i}: {input:?}");
            counts[0]+=1;
        } else {
            assert_eq!((n,job),(-4294967296,[6,0]),"{i}: {input:?}");
            counts[1]+=1;
        }
        let tag=[0,6,10][next()%3];
        let expected=valid.and_then(|text|{
            let answer=match tag {
                0=>text.to_string(),
                6=>text.replace("endEditing(false)","endEditing(true)"),
                _=>text.replacen("field.window === window","field.isDescendant(of: self)",1)
            };
            (tag==0 || answer!=text).then_some(answer)
        });
        let cap=if i%4==0 {next()%(dst.len()+1)} else {dst.len()};
        dst.fill(0xa5);
        let n=at_fields_swift(tag,&input,&mut dst[..cap]).unwrap();
        let want=match expected {
            Some(s) if s.len()<=cap=>{
                assert_eq!(&dst[..s.len()],s.as_bytes(),"{i}: {input:?}");
                counts[2]+=1;
                s.len() as i64
            }
            Some(s)=>-(s.len() as i64),
            None=>-4294967296,
        };
        assert_eq!(n,want,"{i}: {input:?}");
        if n<0 {
            assert!(dst.iter().all(|b| *b==0xa5),"{i}: {input:?}");
            counts[3]+=1;
        }
        let symbols=String::from_utf8_lossy(&input);
        let tag=(next()%3) as u32;
        let expected=if tag==2 {!symbols.contains("KeyboardHost")} else {
            symbols.contains("SceneSlider")== (tag==1) && symbols.contains("UISlider")== (tag==1)
                && symbols.contains("SceneSelect")== (tag==0)
        };
        assert_eq!(at_fields_symbols(tag,symbols.as_bytes()).unwrap(),expected,"{i}: {input:?}");
        counts[4+usize::from(!expected)]+=1;
        let mut map=symbols.into_owned();
        for _ in 0..next()%4 {
            map.push_str(["# Dead Stripped Symbols:", " _exact_clock_shown_identifiers", "\n", "\r\n", "x"][next()%5]);
        }
        let live=map.split_once("# Dead Stripped Symbols:").map_or(map.as_str(),|(s,_)|s);
        let wanted=live.lines().any(|line|line.ends_with(" _exact_clock_shown_identifiers"));
        assert_eq!(k::ffi::at_fields_map(map.as_bytes()).unwrap(),wanted,"{i}: {map:?}");
        counts[6+usize::from(!wanted)]+=1;
    }
    println!("{counts:?}");
}
