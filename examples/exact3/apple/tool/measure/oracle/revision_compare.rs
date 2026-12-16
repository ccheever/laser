pub fn compare(n:usize) {
    use crate::k;
    let mut count=0;
    let mut tests=String::new();
    let mut old=vec![0;4096];let mut new=vec![0;4096];let mut out=vec![0;16384];
    let mut seed=0x1192u64;
    let mut rows=0;
    for i in 0..n {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let value=1+seed%65536;
        let key=format!("rust:fixture{}",value%256);
        let app=if i%3==0{"hello"}else{"list"};
        let after=if i%9==1{"none"}else{"hello"};
        let eol=if i%2==0{"\n"}else{"\r\n"};
        let s=format!("# {value}{eol}[hello]{eol}executable_bytes=16384{eol}bundle_bytes=4096{eol}");
        let input=match i%13{
            0=>format!("{s}x=[1,2,{{name='key'}}]"),
            1=>format!("{s}broken = ["),
            2=>format!("{s}[other]\nx={value}"),
            3=>format!("{s}x='''aaa\nbbb'''"),
            4=>format!("{s}# {}",char::from((i/13) as u8)),
            _=>s.clone()
        };
        let row=format!("[{app}]\nexecutable_bytes={value}\nbundle_bytes=4096");
        let r=add_row(&input,after,app,&row).map_err(String::from);
        let size=k::at_measure_add(input.as_bytes(),after.as_bytes(),app.as_bytes(),row.as_bytes(),&mut old,&mut new,&mut out).unwrap();
        assert!(size>=5,"{i} {input:?} {row:?} {size}");
        let payload=5+u32::from_le_bytes(out[1..5].try_into().unwrap())as usize;
        match r{
            Ok(bytes)=>{assert!(out[0]<=2);assert_eq!(&out[payload..size as usize],bytes.as_bytes(),"row {i} {input:?} {row:?}")}
            Err(e) if e.contains("the ledger has no")=>{assert_eq!(out[0],3);assert_eq!(&out[payload..size as usize],e.as_bytes())}
            Err(_)=>assert_eq!(out[0],4,"{i} {input:?} {row:?}"),
        }
        count+=1;
        let measured=Ledger::from([(key.clone(),value)]);
        let mut wire=vec![];super::put_word(&mut wire,&key);wire.extend(value.to_le_bytes());
        let row=render(app,&measured,(value,value));
        let original=if i%7==0{add_row(&s,"hello",app,&row).unwrap()}else{s};
        let expected=add_row(&original,after,app,&row).map_err(String::from);
        let size=k::at_measure_revise(original.as_bytes(),after.as_bytes(),app.as_bytes(),&wire,value,value,&mut old,&mut new,&mut out).unwrap();
        assert!(size>=5,"{i} {original:?} {value} {size}");
        let payload=5+u32::from_le_bytes(out[1..5].try_into().unwrap())as usize;
        let (code,bytes)=match expected{
            Ok(v)=>{
                let parsed=parse_device_limits(&v).unwrap();
                let result=check_size(app,&measured,&Sizes{executable_bytes:value,bundle_bytes:value},product_limit(&parsed,app).unwrap());
                assert!(result.failures.is_empty());
                if v==original{(0,String::new())}else{(1,v)}
            }
            Err(e)=>(3,e),
        };
        assert_eq!(out[0],code,"{i} {original:?} {value}");
        assert_eq!(&out[payload..size as usize],bytes.as_bytes(),"revise {i} {original:?} {value}");
        if i<10{tests+=&json!([original,after,app,wire,value,code,bytes]).to_string();tests+="\n"}
        rows+=1;
    }
    std::fs::write("revision-fixed.jsonl",tests).unwrap();
    println!("add {count}\nrevise {rows}");
}
