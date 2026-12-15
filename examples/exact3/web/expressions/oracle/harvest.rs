use super::*;
use std::io::Write;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub(super) fn emit(dst: &mut std::fs::File, kind: &str, tag: u64, args: &[&str], answer: Result<String,String>) {
    let mut input = vec![];
    for arg in args {
        input.extend_from_slice(&(arg.len() as u32).to_le_bytes());
        input.extend_from_slice(arg.as_bytes());
    }
    let (status, text) = match answer { Ok(s) => (0,s), Err(e) => (1,e) };
    writeln!(dst, "{kind}\t{tag}\t{}\t{status}\t{}", hex(&input), hex(text.as_bytes())).unwrap();
}

#[test]
fn web_expressions_harvest() {
    let mut file = std::fs::File::create(std::env::var("EXPR_VECTORS").unwrap()).unwrap();
    let dst = &mut file;
    let fixture = include_str!("number_rows_tests.rs").split_once("contract::compile(").unwrap().1
        .split_once(").unwrap()").unwrap().0;
    let source: String = serde_json::from_str(fixture).unwrap();
    let full = contract::compile(&source).unwrap();
    let empty = contract::compile("component App\n  view\n    text \"label\"\n").unwrap();
    for flags in 0..8 {
        let plan = Plan::new(if flags & 2 != 0 { &full } else { &empty });
        if flags & 1 != 0 { Helper::Parsed.require(&plan); }
        let tx = flags & 4 != 0;
        let (script, anchor) = if tx {
            (include_str!("mutation.js"), "row.decode(parsed)")
        } else {
            (include_str!("resource.js"), "value=resource.decode(parsed)")
        };
        let mut cases = vec![String::new(),anchor.to_owned(),format!("é{anchor}🙂"),anchor.repeat(2)];
        if flags & 3 == 3 {
            cases.extend([script.to_owned(),script.replace(anchor,""),script.replace(anchor,&anchor.repeat(2))]);
        }
        let mut seed = 38951u32;
        for _ in 0..4 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            cases.push(format!("{seed}{}{}", anchor.repeat((seed % 4) as usize), &anchor[..seed as usize % anchor.len()]));
        }
        for s in cases {
            emit(dst,"wire",flags,&[&s],crate::number_rows::wire(&plan,s.clone(),tx));
        }
    }
    for (index, d) in Opcode::ALL.iter().map(|op|opcode(*op))
        .chain(Stdlib::ALL.iter().map(|f|function(*f))).enumerate() {
        let (tag, text) = match d {
            Disposition::Lowered(s)=>(0,s),
            Disposition::Elsewhere(s)=>(1,s),
            Disposition::Refused(s)=>(2,s),
        };
        emit(dst,"disposition",index as u64,&[],Ok(format!("{}{text}",char::from(tag))));
    }
    for &op in Opcode::ALL.iter() {
        let n=primitive_arity(op).unwrap_or(0);
        emit(dst,"arity",op as u64,&[],Ok(char::from(n as u8).to_string()));
        if n>0 {
            for scalar in [false,true] {
                let args=["a.é","(-0)"];
                emit(dst,"primitive",op as u64+256*scalar as u64,&args,Ok(primitive(op,&args[..n],scalar)));
            }
        }
        if let Some(page)=page_read(op,0) {
            emit(dst,"page",op as u64,&["0"],Ok(page));
            emit(dst,"page",op as u64,&["4294967295"],Ok(page_read(op,u32::MAX).unwrap()));
        } else {
            emit(dst,"page",op as u64,&["7"],Err(String::new()));
        }
    }
    for form in ["","{0} {1}{2}","{+01} {{2}} {3}","{-1} {00} {18446744073709551616}","é{}🙂{","{0{{1}","{+}","{4294967296}"] {
        let args=["{1}","峰",""];
        emit(dst,"print",0,&[form,args[0],args[1],args[2]],Ok(print(form,&args)));
    }
    for &f in Stdlib::ALL.iter() {
        if let Disposition::Lowered(form)=function(f) {
            emit(dst,"print",0,&[form,"x","y","z"],Ok(print(form,&["x","y","z"])));
        }
    }
    for args in [["","",""],["ok","1","2"],["x?y:z","é","false"]] {
        emit(dst,"conditional",0,&args,Ok(conditional(args[0],args[1],args[2])));
    }
    let plan=Plan::new(&empty);
    let census=crate::census::Census::default();
    dataset::harvest(dst,&plan);
    dataset::harvest_constants(dst);
    facts(dst,&plan);
    merge_cases(dst);
    page_cases(dst,&plan);
    arguments(dst);
    dataset::harvest_status(dst);
    dataset::harvest_groups(dst);
    dataset::harvest_paint(&plan);
    super::read_harvest::harvest(dst);
    for flag in [false,true] {
        plan.facts.expr_finite.set(flag);
        emit(dst,"finite",flag as u64,&[],Ok(finite_helper(&plan).to_string()));
        plan.facts.route_encode.set(flag);
        for h in Helper::ALL {
            let helpers=Helpers::default().with(h);
            plan.facts.expr_helpers.set(helpers);
            let text=format!("{SCRIPT_START}é}})()</script>");
            emit(dst,"script",0,&[&text,&crate::head::helper(&plan,&census),
                &helpers.definitions(plan.facts.development,flag).unwrap(),crate::routes::encoder(&plan,false)],
                script(&plan,text.clone(),flag,false,&census));
        }
    }
    let short=SCRIPT_START.to_string();
    let fresh=Plan::new(&empty);
    emit(dst,"script",0,&[&short,&crate::head::helper(&fresh,&census),"",crate::routes::encoder(&fresh,false)],script(&fresh,short.clone(),false,false,&census));
    let mut scalars=vec![(0,0,"",Value::Unit),(1,0,"",Value::Bool(false)),(1,1,"",Value::Bool(true)),
        (4,0,"",Value::list(vec![])),(5,0,"",Value::record(vec![])),(6,0,"",Value::NONE),
        (7,0,"",Value::some(Value::NONE))];
    for s in ["","é","123456789012345🙂","\0","bad\0field","012345678901234\0","<-->\u{2028}\u{2029}"] {
        scalars.push((3,0,s,Value::str(s)));
    }
    for n in [-0.,1e-7,1e-6,1e21,-1.25,f64::MIN_POSITIVE,f64::from_bits(1),f64::MAX,f64::NAN,f64::INFINITY,f64::NEG_INFINITY] {
        scalars.push((2,n.to_bits(),"",Value::Number(n)));
    }
    for (tag,bits,text,v) in scalars {
        for wrapped in [false,true] {
            if tag==7 && !wrapped {continue}
            let value=if wrapped { Value::some(v.clone()) } else { v.clone() };
            emit(dst,"literal",bits,&[&format!("{}",tag+8*wrapped as u8),text],literal(&value).ok_or_else(String::new));
            let answer=match scalar::text(&value) {
                None=>Err("invalid".into()),Some(None)=>Err("omit".into()),Some(Some(s))=>Ok(s),
            };
            emit(dst,"scalar",bits,&[&format!("{}",tag+8*wrapped as u8),text],answer);
        }
    }
}

#[path="dataset-format.rs"]
mod scalar;
