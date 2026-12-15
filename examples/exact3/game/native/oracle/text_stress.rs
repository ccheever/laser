// Generate typed Rust strings, preserving the public error text of the script parser.
fn main() {
    let mut seed=0x315c2ab7u32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223); (seed>>8) as usize};
    let values=["","-0","-1.5","+.2","3.1e5","1e-43","1e38","3e309","nan","inf","0.49999999999999994","1.","2.01","-","12.3.4","256","4294967296","18446744073709551616","18446744073709551615","0","1","猫","\0"];
    let pieces=["", "cat", "#", "🦀", "x\r\n", "\\", "\"","\n","\t","\\u0000","\\n","\\\"","\\r","\\t","\\a","\\猫","\0"," ","␀","\u{3000}"];
    let gaps=["", " ", "\t","\r","\u{3000}", "\u{a0}","\n"];
    let names=["", "x", "xx", "a","猫","data","key","\""];
    let ops=["warm","start","hold","carry","adopt","draw","show","resume","step","input","forked","end"];
    let mut n=0usize;
    for i in 0..1_000_000 {
        macro_rules! pick {($a:expr)=>{{$a[next()%$a.len()]}}}
        let ch=char::from((i&255) as u8);
        let a=pick!(values);
        let b=pick!(values);
        let tick=if i%17==0{a.to_string()}else{(next()%99).to_string()};
        let sep=pick!(gaps);
        let v=match next()%18 {
            0=>format!("key Key{ch} down"),1=>format!("key {} up",pick!(pieces)),
            2=>format!("motion {a} {b}"),3=>format!("wheel {a} {b}"),
            4=>format!("size {a}x{b} {}",pick!(values)),5=>format!("button {} down",pick!(["MouseBack","MouseLeft","MouseRight","Unknown"])),
            6=>format!("pad {a} joined {b}"),7=>format!("pad {} left",next()),
            8=>format!("pad 2 button {} up",pick!(["GamepadSouth","GamepadHome","MouseBack"])),
            9=>format!("pad 9 axis GamepadLeftX {b}"),
            10=>format!("pointer {a} {b} {}",pick!(["down","move","up","cancel","hover"])),
            11=>format!("args {:02x}{}",next()%256,pick!(["ab","+f","z","","é"])),
            12=>format!("args {}", "12".repeat(next()%65)),
            13=>format!("lock {}",pick!(["granted","lost","bad"])),
            14=>format!("focus {}",pick!(["gained","lost","bad"])),15=>format!("draw {a}"),
            16=>format!("key {a} {b}"),_=>format!("draw 0 # {ch}"),
        };
        let s=format!("{}{}{}{}{}",pick!(["","0 draw 1\n","51 args ff\r\n"," #\n"]),tick,sep,v,pick!(["","\n"," # a"," extra","\n1 draw 0","\r"]));
        let expected=script(&s);
        let actual=adapted::script(&s);
        assert_eq!(actual,expected,"script {i}: {s:?}");
        let key=pick!(names);
        let field=if i%6==0{pick!(names)}else{key};
        let val=match next()%9{
            0=>"true".into(),1=>"false".into(),2=>format!("{a}{b}"),3=>format!("{}",next()),
            4=>format!("{}.{:06}",next(),next()),5=>format!("\"{}\\",pick!(pieces)),
            6=>format!("\"{ch}{}{}\"",pick!(pieces),pick!(pieces)),
            7=>format!("\"{}{}\"","a".repeat(next()%257),pick!(pieces)),_=>a.to_string()
        };
        let line=format!("{}\"{field}\"{}{}{}{val}{}",pick!(["{","{\"x\":null,","","hey ","[["]),sep,pick!([":",":",":",":","?"]),pick!(gaps),pick!(["","}",",\"x\":1}","...","true","\n"]));
        assert_eq!(json_str(&line,key),adapted::json_str(&line,key),"string {i}: {key:?} {line:?}");
        assert_eq!(json_bool(&line,key),adapted::json_bool(&line,key),"bool {i}: {key:?} {line:?}");
        assert_eq!(json_u64(&line,key),adapted::json_u64(&line,key),"u64 {i}: {key:?} {line:?}");
        assert_eq!(json_f32(&line,key).map(f32::to_bits),adapted::json_f32(&line,key).map(f32::to_bits),"f32 {i}: {key:?} {line:?}");
        let quoted=escape_json(&line);
        let mut dst=vec![0;quoted.len()];
        assert_eq!(native::gn_quote(line.as_bytes(),&mut dst).unwrap(),dst.len() as u64,"quote {line:?}");
        assert_eq!(quoted.as_bytes(),dst,"quote {line:?}");
        let op=if i%3==0 {format!("{}{ch}",pick!(ops))}else{pick!(ops).to_owned()};
        let held=i%5==0;
        let staged=i%7==0;
        let command=match ops.iter().position(|&k| k==op) {
            Some(8) if held||staged=>12,Some(9) if held||staged=>13,Some(11)=>14,Some(j)=>j as u32+1,None=>0
        };
        assert_eq!(native::gn_reload_op(op.as_bytes(),held,staged).unwrap(),command,"{op:?}");
        let digest=next() as u64;
        let id=format!("{digest:016x}");
        let paths=format!("short\r\n{id} {ch}{v}\n0000000000000000 x");
        let refusal=format!("{} {}",a,if i%2==0 {id.as_str()}else{"0000000000000000"});
        let expected=paths.lines().find(|l|l.len()>17 && l.is_char_boundary(16) && refusal.contains(&l[..16]));
        let mut span=[0;2];
        let got=native::gn_source_file(paths.as_bytes(),refusal.as_bytes(),&mut span).unwrap();
        assert_eq!(got.then(||&paths.as_bytes()[span[0] as usize..span[1] as usize]),expected.map(|l|&l.as_bytes()[17..]),"paths {paths:?} {refusal:?}");
        let manifest=&s.as_bytes()[..s.len().min(256)];
        let mut digest_bytes=[0u8;64];
        for (j,x) in sha256(manifest).into_iter().enumerate(){
            digest_bytes[2*j]=b"0123456789abcdef"[(x>>4) as usize];
            digest_bytes[2*j+1]=b"0123456789abcdef"[(x&15) as usize];
        }
        if i%2==0{digest_bytes[next()%64]^=1;}
        let pin=match i%7{0=>None,1=>Some(s.as_str()),_=>Some(std::str::from_utf8(&digest_bytes).unwrap())};
        let expected=match pin_check(manifest,pin){Ok(())=>0,Err(_) if pin.is_none()=>1,Err(_)=>2};
        assert_eq!(native::gn_wharf_pin(manifest,pin.unwrap_or("").as_bytes(),pin.is_some()).unwrap(),expected,"pin {pin:?} {manifest:?}");
        let flag=match i%3{0=>"--check-window",1=>"--check-windox",_=>&s};
        assert_eq!(native::gn_editor(2,1,flag.as_bytes(),&mut []).unwrap()==4,flag=="--check-window","{flag:?}");
        n+=1;
    }
    println!("{n} each: script, reload string/bool/u64/f32, quote, reload operation, catalogue lookup, manifest pin, editor flag");
}
