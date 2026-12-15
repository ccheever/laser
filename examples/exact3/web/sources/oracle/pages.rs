type Checked<T> = Result<T, String>;
fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}

fn main() {
    let keyed = include_str!("sources-keyed.js");
    let scalar = [
        "for(const r of resources){const enabled=r.gate();if(enabled!==r.enabled){",
        "else if(r.enabled!==before[index]||forced.has(index))",
        "resources:resources.map(r=>(",
        "...saved.resources);",
        "row.active=null;row.pending=false;row.failed=!success;row.failure=answer.failure||null;if(success)row.value=answer.value;",
        "for(const entry of wanted)if(!entry.capability){",
    ];
    let tx=scalar.join("\n");
    for app in [false,true] {
        println!("helpers\t0\t{}\t\t+{}",app as u8,hex(&pages::page_helpers(app)));
        let run=|s:&str| {
            let mut gates=s.to_owned();
            let r=pages::members(&mut gates,app).map(|_|gates);
            emit("members",false,app,s,r);
        };
        run(keyed);
        for anchor in ["const row=resources[index],enabled=f.gate(item)","\n        return index;"] {
            for change in ["".to_owned(),anchor.repeat(2)] {
                run(&keyed.replace(anchor,&change));
            }
        }
        for family in [false,true] {
            let input=if family {format!("{tx}{keyed}")} else {tx.clone()};
            let run=|s:&str| emit("pages_emit",family,app,s,pages::wire(s.to_owned(),family,app));
            run(&input);
            for hook in scalar.into_iter().chain(["if(!f.entries)return;"]) {
                if !input.contains(hook) || family && scalar[..2].contains(&hook) || !app && hook==scalar[5] {continue;}
                for change in ["".to_owned(),hook.repeat(2)] {
                    run(&input.replace(hook,&change));
                }
            }
        }
    }
}

fn emit(name:&str,family:bool,app:bool,s:&str,result:Checked<String>) {
    let value=match result {
        Ok(body)=>format!("+{}",hex(&body)),
        Err(e)=>format!("-{}",hex(&e))
    };
    println!("{name}\t{}\t{}\t{}\t{value}",family as u8,app as u8,hex(s));
}
