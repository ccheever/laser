// Compiled only in a temporary copy of the original, unoverlaid crate.
// Compare returned wire bytes, including the sign of zero, and refusals.
#[cfg(test)]
mod cd_generated {
    extern crate cd_bridge as k;
    use super::{cd_tables, host_facts as host, polls, kept};
    use exact_plan::{TypeKind, Value, builder::PlanBuilder};

    const N: usize = 1_000_000;
    const SEED: u64 = 0x5588_3cda_0193_7201;
    fn draw(x:&mut u64)->usize {
        *x=x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (*x>>32) as usize
    }

    fn corrupt(s:&mut Vec<u8>,i:usize,r:usize) {
        if s.is_empty(){return}
        let j=r%s.len();
        match i%17 {
            0=>s[j]=(i/17) as u8,
            1=>s.truncate(j),
            2=>s.insert(j,0xff),
            3=>s.push(0),
            4=>s[j]=b'\n',
            5=>s[j]=b'"',
            _=>{}
        }
    }

    fn answer(bytes:&[u8],n:u32)->Option<&[u8]> {
        (n!=0).then(||&bytes[..n as usize])
    }

    #[test]
    fn cd_generated_json() {
        let mut b=PlanBuilder::new(0,0);
        let s=b.primitive(TypeKind::String);
        let n=b.primitive(TypeKind::Number);
        let flag=b.primitive(TypeKind::Bool);
        let list=b.list_with_maximum(n,std::num::NonZeroU32::new(2));
        let ty=b.record("Data",&[("a",s),("b",n),("xs",list)]);
        let rec=b.record("Activity",&[("linked",flag),("xs",list)]);
        let opt=b.option(rec);
        let key=b.constant(&Value::str("s"));
        b.source("exactSurface",&[s],ty);
        b.resource("screen","exactSurface",&[key],ty,None);
        b.source("exactActivities",&[],opt);
        b.resource("acts","exactActivities",&[],opt,None);
        let p=b.plan();
        let (t,f,mut names)=cd_tables(p);
        let at=names.len() as u32;
        names.extend(b"\x0c\0\0\0exactSurface\x01\0\0\0s");
        let selectors=[at,0,1,0,6,ty.0];
        let code=[2,0,0,0,0,40];
        let mut facts=host::HostFacts::default();
        let mut seed=SEED;
        let mut dst=[0;2048];
        let mut accepted=[0usize;4];
        for i in 0..N {
            let r=draw(&mut seed);
            let d=draw(&mut seed);
            let text=[r"\u+041",r"\uD800",r"\ud83d\ude3e",r"\u0000",r"\uDC00","🍒","",r#"\""#,"\\t","\\x11","\r\n"][r%11];
            let a=match d%10 {
                0=>"-0".into(),1=>"1e309".into(),2=>"1e-400".into(),3=>"1.".into(),
                4=>"0.0".into(),5=>"01".into(),_=>format!("{}.{}e-{}",r,d,d%321)
            };
            let xs=match (r>>9)%6 {
                0=>"".into(),1=>"true".into(),2=>format!("{a},0,1"),
                3=>format!("{r},-0"),4=>format!("[{r}]"),_=>a.clone()
            };
            let mut input=match (r>>16)%9 {
                0=>format!("{{\"a\":\"{text}{d}\",\"b\":{a},\"xs\":[{xs}]}}"),
                1=>format!("{{\"a\":\"{text}\",\"\\u0061\":{d}}}"),
                2=>format!("{{\"xs\":[{xs}],\"linked\":false,\"k\":{d}}}"),
                3=>format!("{{\"b\":{a},\"a\":\"{text}\"}}"),
                4=>{let depth=d%35;format!("{{\"a\":{}{r}{}}}","[".repeat(depth),"]".repeat(depth))},
                5=>format!("{{\"xs\":[{xs}],\"nested\":{{\"v\":null,\"id\":{d}}}}}"),
                6=>format!("{{\"a\":\"{text}\",\n\"v\":{r}}}"),
                7=>format!("{{\"b\":{a},\"xs\":[{xs}]}}"),
                _=>format!(" \t{{\"xs\":[{xs}],\"id\":{d}}}\r\n")
            }.into_bytes();
            corrupt(&mut input,i,d);
            let text=core::str::from_utf8(&input).ok();
            let obj=text.is_some_and(|v|host::validate_surface_record(p,"other",v));
            let valid=text.is_some_and(|v|host::validate_surface_record(p,"s",v));
            assert_eq!(k::cd_surface_object(&input).unwrap(),obj,"object {i} {input:?}");
            assert_eq!(k::cd_validate_surface_record(&selectors,&[at+16],&t,&f,&names,&code,b"s",&input,&mut dst).unwrap(),valid,"validate {i} {input:?}");
            facts.activities_linked=i%2==0;
            if let Some(v)=text {
                facts.surfaces.insert("s".into(),v.to_owned());
                facts.activities_json=Some(v.to_owned());
            }
            let surface=text.and_then(|_|host::project(p,&p.resources[0],&facts)).map(|v|v.to_bytes());
            let n=k::cd_project_surface(&input,&t,&f,&names,ty.0,false,false,&mut dst).unwrap();
            assert_eq!(answer(&dst,n),surface.as_deref(),"surface {i} {input:?}");
            let acts=text.and_then(|_|host::project(p,&p.resources[1],&facts)).map(|v|v.to_bytes());
            let n=k::cd_project_activities(&input,&t,&f,&names,opt.0,false,facts.activities_linked,&mut dst).unwrap();
            assert_eq!(answer(&dst,n),acts.as_deref(),"activities {i} {input:?}");
            for (j,ok) in [obj,valid,surface.is_some(),acts.is_some()].into_iter().enumerate(){accepted[j]+=ok as usize;}
        }
        for (kind,n) in ["object","validate","surface","activities"].into_iter().zip(accepted) {
            println!("GENERATED {kind} {N} {n}");
        }
    }

    #[test]
    fn cd_generated_modules() {
        let mut b=PlanBuilder::new(0,0);
        let n=b.primitive(TypeKind::Number);
        let ty=b.record("Sample",&[("timestamp",n),("sequence",n),("marker",n)]);
        let p=b.plan();
        let (t,f,names)=cd_tables(p);
        let mut seed=SEED^1;
        let mut dst=[0;128];
        let mut accepted=0;
        for i in 0..N {
            let r=draw(&mut seed);
            let d=draw(&mut seed);
            let period=match r%13 {
                0=>"1e400".into(),1=>"1e-400".into(),2=>"0".into(),3=>".25".into(),
                4=>"1.".into(),5=>"+2.5".into(),6=>"00.1".into(),7=>"-1".into(),
                8=>format!("bad,\"default\":{d}"),_=>format!("{r}.{}e-{}",d,d%325)
            };
            let gap=[" ","\u{2003}","\n","", "\t", "\u{a0}"][d%6];
            let nested=if i%3==0 {"\"other\":{\"v\":3},"}else{""};
            let mut input=format!("{{\"default\":{{\"timestamp\":-{d},\"marker\":{r}}},\"poll\":{gap}{{{nested}\"default\"{gap}:{gap}{period}}}}}").into_bytes();
            corrupt(&mut input,i,r);
            let entry=core::str::from_utf8(&input).ok().and_then(|s|polls::from_module(p,7,ty,s));
            let mut w=[0;6];
            let n=k::cd_poll_event(0,&input,7,ty.0,&mut w,0,0,0,false,&t,&f,&names,&mut dst).unwrap();
            assert_eq!(answer(&dst,n),entry.as_ref().map(|e|e.value.to_bytes()).as_deref(),"module {i} {input:?}");
            if let Some(e)=entry {
                assert_eq!([w[0],w[1],w[2]],[e.period.to_bits(),e.next_ms.to_bits(),e.seq],"period {i} {input:?}");
                assert_eq!((w[5]!=0).then_some(w[3]),e.marker.map(f64::to_bits),"marker {i} {input:?}");
                accepted+=1;
            }
        }
        println!("GENERATED modules {N} {accepted}");
    }

    fn validator<'a>(text:&'a [u8],range:u64)->Option<&'a str> {
        if range==0 {return None;}
        Some(core::str::from_utf8(&text[(range>>32) as usize..(range&0xffffffff) as usize]).unwrap())
    }

    #[test]
    fn cd_generated_kept() {
        let mut b=PlanBuilder::default();
        let n=b.primitive(TypeKind::Number);
        let source=b.source("load",&[],n);
        b.fetch(source,"GET","/foo","",&[],&[],"","","");
        let r=b.resource("feed","load",&[],n,None);
        b.set_resource_keep(r);
        let p=b.plan();
        let (types,fields,mut names)=cd_tables(p);
        let resources=[names.len() as u32,n.0,5,0];
        names.extend(b"\x04\0\0\0feed");
        let mut seed=SEED^2;
        let mut accepted=[0usize;5];
        for i in 0..N {
            let x=draw(&mut seed);
            let y=draw(&mut seed);
            let mut val=Value::Number(f64::from_bits(((x as u64)<<32)|y as u64)).to_bytes();
            if i%4==0 {val[0]=(i/4) as u8;}
            if i%9==0 {val.truncate(y%10);}
            let conforms=Value::from_bytes(&val).is_ok_and(|v|v.conforms(p,n));
            assert_eq!(k::cd_conforms(&val,&types,&fields,&names,n.0).unwrap(),conforms,"typed {i} {val:?}");
            let scoped=i%3==0;
            let mut image=b"EXKP".to_vec();
            image.extend(if scoped {4u16}else{3u16}.to_le_bytes());
            if scoped {image.extend(b"\x01\0a");}
            image.extend(b"\x01\0\x04\0feed");
            image.extend([(x%256) as u8;32]);
            image.extend(b"\x01\0e\0\0");
            image.extend((val.len() as u32).to_le_bytes());
            image.extend(&val);
            corrupt(&mut image,i,x);
            let account=scoped.then_some("a");
            let decoded=kept::KeptImage::decode_for_account(p,&image,account);
            let mut rows=[0;10];
            let used=k::cd_decode_for_account(&image,b"a",scoped,&types,&fields,&resources,&names,&mut rows).unwrap();
            assert_eq!((used!=u32::MAX).then_some(used as usize),decoded.as_ref().map(|d|d.entries.len()),"image {i} {image:?}");
            if let Some(ref data)=decoded {
                if let Some(entry)=data.entries.get("feed") {
                    let v=rows[4] as usize+4;
                    assert_eq!(entry.value.to_bytes(),&image[v..],"value {i} {image:?}");
                    assert_eq!(entry.key,&image[rows[1] as usize..][..32],"key {i} {image:?}");
                }
            }
            let header=["ETag","LAST-modified","cache-control","Vary","other"][x%5];
            let mut input=match y%11 {
                0=>format!(" {x}, No-StOrE = 1"),
                1=>format!("{x},\u{2003}* "),
                2=>format!("\r{x}\n"),
                3=>"a".repeat(511+(x%3)),
                4=>format!("é{x}\0"),
                5=>format!("x={x},,no-store,"),
                _=>format!(" \"{x}\" ")
            }.into_bytes();
            corrupt(&mut input,i,y);
            let text=core::str::from_utf8(&input).ok();
            let expected=text.and_then(kept::valid_validator);
            let range=k::cd_valid_validator(&input).unwrap();
            assert_eq!(validator(&input,range),expected.as_deref(),"validator {i} {input:?}");
            let mut offsets=[0;2];
            let ok=k::cd_extract_validators(header.as_bytes(),&input,&mut offsets,0).unwrap();
            assert!(ok);
            let headers=text.map(|v|vec![(header.to_owned(),v.to_owned())]).unwrap_or_default();
            let (etag,modified)=kept::extract_validators(&headers);
            assert_eq!((validator(&input,offsets[0]),validator(&input,offsets[1])),(etag.as_deref(),modified.as_deref()),"headers {i} {input:?}");
            let bits=if text.is_none(){u32::MAX}else{u32::from(kept::says_no_store(&headers))+2*u32::from(kept::says_vary_star(&headers))};
            assert_eq!(k::cd_forbids_keep(header.as_bytes(),&input).unwrap(),bits,"policy {i} {input:?}");
            for (j,ok) in [conforms,decoded.is_some(),expected.is_some(),etag.is_some()||modified.is_some(),bits==1||bits==2].into_iter().enumerate(){accepted[j]+=ok as usize;}
        }
        for (kind,n) in ["conforms","image","validator","extract","policy"].into_iter().zip(accepted){
            println!("GENERATED {kind} {N} {n}");
        }
    }
}

#[test]
fn cd_generated_selectors() {
    extern crate cd_bridge as k;
    use exact_plan::{builder::PlanBuilder, TypeKind};
    let mut b=PlanBuilder::new(0,0);
    let s=b.primitive(TypeKind::String);
    let ty=b.record("Data",&[("a",s)]);
    let key=b.constant(&Value::str("s"));
    b.source("exactSurface",&[s],ty);
    b.resource("screen","exactSurface",&[key],ty,None);
    let mut p=b.plan().clone();
    let mut names=b"\x0c\0\0\0exactSurface".to_vec();
    let mut offsets=Vec::new();
    for name in p.strings.iter() {
        offsets.push(names.len() as u32);
        names.extend((name.len() as u32).to_le_bytes());
        names.extend(name.as_bytes());
    }
    let mut seed=0xe992_2d63_d354_629du64;
    let mut ok=[0usize;2];
    let mut total=0;
    for i in 0..1_000_000 {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let r=(seed>>32) as u32;
        let id=r%offsets.len() as u32;
        let mut body=[2,0,0,0,0,40];
        body[1..5].copy_from_slice(&id.to_le_bytes());
        match i%5 {
            0=>body[0]=(i/5) as u8,
            1=>body[5]=(i/5) as u8,
            _=>{}
        }
        p.code.to_mut()[key.offset as usize..][..6].copy_from_slice(&body);
        let row=&p.resources[0];
        let expected=host_facts::surface_name(&p,row);
        let actual=k::cd_host_surface_name(row.args.len,&body).unwrap();
        assert_eq!((actual!=u32::MAX).then(||p.str(exact_plan::StrId(actual))),expected,"literal {i} {body:?}");
        let name=if r%3==0 {"absent"} else {p.str(exact_plan::StrId(id))};
        let reads=host_facts::plan_reads_surface(&p,name);
        assert_eq!(k::cd_plan_reads_surface(&[0,0,1,0,6,ty.0],&offsets,&names,&body,name.as_bytes()).unwrap(),reads,"selector {i} {body:?} {name:?}");
        ok[0]+=usize::from(expected.is_some());
        ok[1]+=usize::from(reads);
        total+=1;
    }
    println!("GENERATED literal {total} {}",ok[0]);
    println!("GENERATED selector {total} {}",ok[1]);
}

#[test]
fn cd_generated_delivery() {
    extern crate cd_bridge as k;
    use exact_plan::{builder::PlanBuilder, TypeKind};
    let mut b=PlanBuilder::new(0,0);
    let s=b.primitive(TypeKind::String);
    let n=b.primitive(TypeKind::Number);
    let list=b.list_with_maximum(s,std::num::NonZeroU32::new(2));
    let ty=b.record("Delivery",&[("seq",n),("interpreted",list)]);
    b.source("exactDelivery",&[],ty);
    b.resource("facts","exactDelivery",&[],ty,None);
    let mut p=b.plan().clone();
    let mut facts=host_facts::HostFacts::default();
    let mut seed=0x52d3e8e1cc1369afu64;
    let mut accepted=0;
    let mut total=0;
    let mut schema=[0;128];
    let mut dst=[0;256];
    for i in 0..1_000_000 {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        p.types[list.0 as usize].elem=match i%7 {0=>None,1=>Some(n),_=>Some(s)};
        let (types,fields,names)=cd_tables(&p);
        let shape=k::cd_host_shape(&types,&fields,&names,ty.0,false,&mut schema).unwrap();
        let count=((seed>>32)%4) as u32;
        let mut encoded=count.to_le_bytes().to_vec();
        facts.delivery.seq=seed;
        facts.delivery.interpreted.clear();
        for j in 0..count {
            let text=match (i+j)%4 {0=>String::new(),1=>format!("λ\0{seed}"),_=>format!("{seed}\n{j}")};
            encoded.extend((text.len() as u32).to_le_bytes());
            encoded.extend(text.as_bytes());
            facts.delivery.interpreted.push(text);
        }
        let expected=host_facts::project(&p,&p.resources[0],&facts).map(|v|v.to_bytes());
        let n=k::cd_project_delivery(&schema[..shape as u32 as usize],b"",b"",b"",b"",b"",&encoded,seed,0,false,(shape>>32) as u32,&mut dst).unwrap();
        assert_eq!((n!=0).then(||&dst[..n as usize]),expected.as_deref(),"delivery {i} {seed} {encoded:?}");
        accepted+=usize::from(n!=0);
        total+=1;
    }
    println!("GENERATED delivery {total} {accepted}");
}
