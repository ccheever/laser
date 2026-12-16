// One invocation at a time. A Rust fallback must be detected even when
// it returns exactly the expected value and every other call still ran.
thread_local! {
    static EXPECTING: std::cell::Cell<&'static str> = const { std::cell::Cell::new("") };
}
fn observed(name:&str) {
    EXPECTING.with(|e| if e.get()==name { e.set("") });
}

fn dispatch(){
    use helpers::{Helper,Helpers};
    let fault=std::env::var("RUST_ANSWER").unwrap_or_default();
    macro_rules! require_call {
        ($name:ident, $oracle:expr, $adapter:expr) => {{
            let entry=stringify!($name);
            let expected=$oracle;
            EXPECTING.with(|e| e.set(entry));
            let answer=if fault==entry {expected.clone()} else {$adapter};
            assert_eq!(answer,expected,"{}",entry);
            if EXPECTING.with(|e| e.get()==entry) {
                eprintln!("missing K call {entry} with correct result");
                std::process::exit(92)
            }
        }};
    }
    let f=Stdlib::ALL[0];
    require_call!(web_call_check, original_calls::check(f) as u32, calls::check(f) as u32);
    require_call!(web_call_can_refuse, original_calls::can_refuse(f), calls::can_refuse(f));
    let vector=|kind:&str|include_str!("vectors.txt").lines().find(|s|s.starts_with(kind)).unwrap().split(' ').collect::<Vec<_>>();
    let source=decode(vector("source 0 ")[2]);
    let h=Helper::ALL[0];
    let plan=Plan{facts:Facts{expr_helpers:Default::default()}};
    let single=Helpers::default().with(h);
    require_call!(web_function_helper,vector("call 0 ")[4].parse::<usize>().unwrap(),helpers::function_helper(f).map_or(17,|x|x as usize));
    require_call!(web_lower_helper_source,source.clone(),h.source().to_owned());
    require_call!(web_lower_has,false,h.needed(&plan));
    require_call!(web_lower_with,source.clone(),Helpers::default().with(h).definitions(false,false).unwrap());
    require_call!(web_lower_union,source.clone(),Helpers::default().union(single).definitions(false,false).unwrap());
    require_call!(web_lower_definitions,decode(vector("defs 1 0 ")[3]),single.definitions(false,false).unwrap());
    require_call!(web_concat_fits,original_concat::concat_fits("x","y"),helpers::concat_fits("x","y"));
    require_call!(web_checked_concat,original_concat::checked_concat("x","y"),helpers::checked_concat("x","y"));
    require_call!(web_lower_concat_chunk,original_concat::concat_fits("a🙂x","ééx"),helpers::segmented("a🙂x","ééx",false,4));
    require_call!(web_lower_concat_chunk,original_concat::checked_concat("",""),helpers::segmented("","",true,4));
    let files=BTreeMap::from([(String::new(),Vec::new())]);
    let file=vector("file 1 ");
    require_call!(web_lower_artifact,file[2].to_owned(),hex(&canonical_artifact_bytes(&files)));
    require_call!(web_lower_artifact,file[3].to_owned(),canonical_artifact_digest(&files));
    let digest=vector("file 0 ")[3].to_owned();
    require_call!(web_lower_sha256,digest.clone(),sha256_hex(b""));
    require_call!(web_lower_publish,digest.as_bytes().to_vec(),publish(&digest,"",&[],&[],&[],0,&[],false).0);
    require_call!(web_lower_review,Ok::<(),String>(()),review(b"",&digest,"","",false,&[],std::iter::empty(),&[],&[],&[],0,&[],false));
    require_call!(web_lower_known,Some("nonfinite literal".to_owned()),known_text(0,0,f64::INFINITY.to_bits(),0,false));
    require_call!(web_lower_walk,1,reduce_codes(0,&[6,0,0,0,0,33,0,40],&[8],&[],&[],&[],&[],&[0,0,0,1],"first").0);
    require_call!(web_lower_fold,([1,0],String::new()),fold_words(23,[1,255,255],"","a",0,0));
    require_call!(web_lower_plan_facts,vec![1,0],plan_facts(&[4,40,6,0,0,0,0,40],&[0,2,2,6],&[0,0]));
    require_call!(web_lower_template_slot,"String(s0)".to_owned(),template_slot("s0"));
    require_call!(web_lower_checked_number,"((v)=>{if(!Number.isFinite(v)||v<0)throw Error('Invalid width');return v})(s0)".to_owned(),checked_number("s0","width",false));
    let mut mapped_rows=[0,0,0,0,0,1,0,0,0,0,1,1,0,0,0,1,2,1];
    require_call!(web_lower_mapped,"(x?a:b)".to_owned(),mapped(&mut mapped_rows,2,true,"abx","test",&[u32::MAX,0,u32::MAX,0,0,4]));
    let field=include_str!("vectors.extra").lines().find(|s|s.starts_with("field ")).unwrap().split(' ').collect::<Vec<_>>();
    let text=decode(field[3].strip_suffix(".").unwrap());
    require_call!(web_lower_field_matches,field[1]=="1",field_matches(&[0,0,0,0,0,1],0,0,0,&[0,text.len() as u32],&text));
    let mut nodes=[0,0,0,0,0,0,0,0,0,0,0,1,0,0,1,0];
    require_call!(web_lower_expand,2,expansion(&mut nodes,&[2,3],&[u32::MAX,0,u32::MAX,0,0,1,1,1],"xx").0);
    require_call!(web_lower_choice,3,choice_bits(0,1,2,0,true));
    require_call!(web_lower_capture_thunk,true,capture(true,true,"@argument:x"));
    require_call!(web_lower_constant,7,constant_flags(2));
    require_call!(web_lower_id_text,9,id_flags(6));
    require_call!(web_lower_navigation_hints,true,navigation(true,0,Some(true)));
    let reuse_vec=vector("reuse ");
    let words:Vec<_>=reuse_vec[3].split(',').filter(|v|!v.is_empty()).map(|v|v.parse().unwrap()).collect();
    require_call!(web_lower_reused,reuse_vec[2]=="1",reuse(&words,reuse_vec[1].parse().unwrap()));
    require_call!(web_lower_hint_values,vec!["a".to_owned()],hint_delta(&[0,0,0,1],1,"a"));
}
