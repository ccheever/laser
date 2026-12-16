"""Lift the test's own builders and comparison closures into the Rust oracle."""
import re
from pathlib import Path

def part(s,a,b):
    i=s.index(a)
    return s[i:s.index(b,i)]

def fixtures(tests):
    directory=tests/"typography"
    modules=[]
    views=Path("../selection/oracle/adapter/views.rs").read_text()
    modules.append("mod views {\n"+views[:views.index("// cp_ancestor_nodes")]+"}\n")
    support=(directory/"support.rs").read_text()
    schemes=part(support,"for (scheme, category)","            for (option, value)")
    modules.append('fn schedule(family: usize, n: usize, seeds: &[(&str,&str)], count: usize) {\n'
        +'let mut order=vec![];\n'+schemes+part(support,"for (seed, required)","                let pid")
        +'''let seed_id=std::iter::once(&("","")).chain(seeds.iter()).position(|x|x.0==*seed).unwrap();
            for stage in 0..3 {
                for i in 0..n {
                    order.extend([(scheme=="dark") as u8,(category!="large") as u8,u8::try_from(seed_id).unwrap(),stage,u8::try_from(i).unwrap()]);
                }
            }
        }}
        assert_eq!(order.len(),count*5);
        println!("{}",json!(["schedule",family,n,seeds,hex(&order)]));
    }''')
    for family,name in enumerate(["line_height","paragraph","spacing","ink"]):
        s=(directory/(name+".rs")).read_text()
        s=re.sub(r'include_str!\("([^"]+)"\)',lambda m:'include_str!('+repr(str((directory/m[1]).resolve())).replace("'",'"')+')',s)
        if name=="line_height": s=s[s.index("fn line_fixture"):]
        head=s[:s.index("#[ignore")].replace("#[test]","").replace("contract::compile(","capture(")
        functions=re.findall(r"^fn (\w+)\(\) \{",head,re.M)
        module="mod "+name+" {\nuse super::*;\n"+head+"\npub fn collect(){\n"
        for f in functions: module+=f+"();\n"
        if name in ("spacing","ink"):
            if name=="ink":
                module+=part(s,"    use std::{cell","    super::type_support")
            # The last call delimiter has exactly four leading spaces.
            calls=s[s.index("    super::type_support::presented("):s.index("\n    )",s.index("    super::type_support::presented("))]
            module+=calls.replace("super::type_support::presented(",f"presented({family},")+"\n);\n"
        else:
            assert schemes.strip() in s
            stages=part(s,"for stage in 0..3", "                            let answer = exchange(").replace("for (id,","let cases_per_stage=cases.len(); for (id,")
            value=part(s,'json!({"text":',',\n                                )),')
            module+="let mut n=0;\n"+stages
            if name=="paragraph":
                module+=part(s,"let expected_lines =","                            assert_eq!")
                module+="paragraph_checks(&id,stage,clamp,expected_lines);\n"
            else: module+="let expected_lines=0;\n"
            module+=f"emit({family},stage,n%(cases_per_stage),&id,{value},expected_lines);n+=1;\n}}}}\n"
            seeds=re.findall(r'"([^"]*)"',part(s,"for seed in [","] {"))[1:]
            required=["",""] if name=="line_height" else ["clamp","text","lineBreakMode"]
            module+="schedule("+str(family)+",n/3,&["+",".join(f'("{a}","{b}")' for a,b in zip(seeds,required))+f"],n*4*{1+len(seeds)});\n"
        module+="}\n"
        if name=="paragraph":
            module+='fn paragraph_checks(id:&str, stage:usize, clamp:i32, expected_lines:usize){\n'
            module+='for row in paragraph_inputs(expected_lines){let row=&row;let mut refused=Vec::<String>::new();\n'
            module+=part(s,'if row["inkLineCount"]','                            refused.extend(compare')
            module+=part(s,'for (a, b) in [','                            errors.extend(')
            module+='paragraph_record(expected_lines,row,&refused);}}\n'
        modules.append(module+"}\n")
    return "\n".join(modules)
