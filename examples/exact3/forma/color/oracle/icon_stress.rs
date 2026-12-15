// Compare the original icon reader with the archive, including error text.
fn main(){
    let mut seed=87917u32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);(seed>>8) as usize};
    let keys=["sf","material","svg","png","SF","sf","svg","svg","material","x",""];
    let spaces=[" ","\t","\n","\u{2003}","\x0b","","  ","\u{85}"," "];
    let parts=["house","..","abc","bubble.left","a,b","聊天","_",":","\\","/",".","\n","\t","\0","0","9","\u{7f}","UP","'","\"","(a)","\u{a0}","\r","-","foo",""];
    let mut buf=[0;8192];let mut seen=0u32;
    for i in 0..1_000_000{
        let mut s=String::new();s.push_str(spaces[next()%spaces.len()]);
        s.push_str(if i%127==0{"Icon("}else{"icon("});
        let count=if i%97==0{0}else{1+next()%4};
        for k in 0..count{
            if k>0{s.push(',')}
            s.push_str(spaces[next()%spaces.len()]);
            let key=keys[next()%keys.len()];s.push_str(key);
            s.push_str(spaces[next()%spaces.len()]);
            if next()%5!=0{s.push('"')}
            for _ in 0..next()%5{s.push_str(parts[next()%parts.len()])}
            if key=="svg"&&next()%4!=0{s.push_str(".svg")}
            if next()%5!=0{s.push('"')}
        }
        if next()%11!=0{s.push(')')}
        let mut expected=Vec::new();
        match sources(&s){
            Ok(v)=>{expected.extend(0u32.to_le_bytes());for item in v{
                let text=item.as_deref().unwrap_or("");
                expected.extend((text.len() as u32).to_le_bytes());expected.extend(text.as_bytes())
            }}
            Err(e)=>{expected.extend(1u32.to_le_bytes());expected.extend(e.as_bytes())}
        }
        let n=k::forma_icons(0,s.as_bytes(),&mut [],&mut [],&mut buf).unwrap() as usize;
        assert!(n<=buf.len()&&buf[..n]==expected,"seed 87917 case {i} input {s:?} Rust {expected:?} K {:?}",&buf[..n.min(buf.len())]);
        seen+=1;
    }
    println!("{seen}");
}
