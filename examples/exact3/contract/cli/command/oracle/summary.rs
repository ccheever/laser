use contract_lower::warning_rank::one_scheme_line;
use serde_json::json;

fn main() {
    let labels = ["First", "Second", "日", "'", "a\tb", "sixth", "seventh", "end"];
    for n in 0..=labels.len() {
        let data = &labels[..n];
        let diagnostics: Vec<_> = data.iter().map(|name| json!({"file": name}).to_string()).collect();
        println!("{}", json!([0,diagnostics,[],format!("[{}]\n",diagnostics.join(","))]));
        println!("{}", json!([1,data,[],format!("{data:?}")]));
        println!("{}", json!([2,data,[],data.join(", ")]));
        let costs: Vec<_> = data.iter().enumerate().map(|(i,name)| (*name,i,i*i+12)).collect();
        let pairs: Vec<_> = costs.iter().flat_map(|(_,n,size)| [*n,*size]).collect();
        let top: Vec<_> = costs.iter().take(5).map(|(name, instances, bytes)| {
            format!("{name}: {bytes} B ({instances} instance{})",if *instances == 1 { "" } else { "s" })
        }).collect();
        println!("{}",json!([3,data,pairs,format!("  own plan code by component (shared bodies counted per use): {}\n",top.join(", "))]));
        let top: Vec<_> = costs.iter().take(5).map(|(name,uses,nodes)| format!("{name} {nodes} ({uses}×)")).collect();
        let line = if costs.is_empty(){String::new()}else{format!("  nodes by component, inlined uses included: {}\n",top.join(", "))};
        println!("{}",json!([4,data,pairs,line]));
        if n>1 {
            let sites:Vec<_> = data.iter().enumerate().map(|(i,name)| format!("{name}:{i}:3 warning [lower-colour-one-scheme] sample")).collect();
            for message in ["four tokens need fixing","two colours each line above says how to repair it","sample (each token's line says its own repair)"] {
                let close=format!("f:1:2 warning [lower-colour-one-scheme] {message}");
                let line=one_scheme_line(&close,&sites);
                println!("{}",json!([5,sites,[],format!("{line}\n   --> here\n"),close]));
            }
        }
    }
}
