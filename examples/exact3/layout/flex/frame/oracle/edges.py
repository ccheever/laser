from rules import change

def observe(src,base,path,body):
    # Keep the actual pair of factory results. The short circuit in any()
    # determines whether a second comparison was requested.
    body=change(body,"        [flex_factory, general_flex_factory]","""        let mut phase=0;
        [flex_factory, general_flex_factory]""")
    body=change(body,"                sizes != measured","""                let differs=sizes!=measured;
                let mut input=vec![phase,0,measured.len()as u32];
                input.extend(measured.iter().chain(&sizes).map(|&n|n as u32));
                exact_layout_flex::f_save(11,&input,&[(phase==0&&!differs) as u32,differs as u32]);
                phase+=1;
                differs""")
    body=change(body,'    format!("{rest} {}", size.parse::<i32>().unwrap() + 1)','''    let result=format!("{rest} {}", size.parse::<i32>().unwrap() + 1);
    exact_layout_flex::f_save(13,&[],&result.bytes().map(u32::from).collect::<Vec<_>>());
    result''')
    path.write_text(body)
    with (src/"lib.rs").open("a") as f:
        f.write("\n#[cfg(test)] mod edge_parser {use super::f_save;\n")
        for name in ("parser.rs","cases.rs"): f.write((base/name).read_text())
        f.write("\n}\n")
