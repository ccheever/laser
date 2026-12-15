#[cfg(test)]
pub(super) fn harvest(dst:&mut std::fs::File,plan:&Plan) {
    use super::web_harvest::emit;
    emit(dst,"definitions",0,&[],Ok(definitions()));
    let mut inputs=vec![
        vec![],
        vec!["abc","0",""],
        vec!["x","0","a"],
        vec!["exact-gesture","0","long <script>-->\u{2028}\u{2029}\n\""],
        vec!["word1","1","","other","2","s0","more","0","é"],
        vec!["a","2","foo()","b","2","y"],
        vec!["exact-selection-color","2","s0"],
        vec!["exact-selection-background","0","blue"],
        vec!["exact-scrollbar-color","0","red"],
        vec!["a","0","a","b","0","b"],
        vec!["a","3",""],
        vec!["a","4",""],
    ];
    for word in ["","0","-","-a","a-","a--a","Ab","zz-2","word-a9","z9-z","aa_b","k","s","symbol","symbol-foo","bitmap","exact","exact-preview","head-title","selection","length","scope","é","foo-bar","quote\""] {
        inputs.push(vec![word,"0","ok"]);
    }
    for native in [false,true] {
        for fields in &inputs {
            let mut pairs=Vec::new();
            for f in fields.chunks_exact(3) {
                pairs.push(if f[1]=="4"{entry("k".into(),false)}else{known(Value::str(f[0])).unwrap()});
                pairs.push(match f[1] {
                    "0"=>known(Value::str(f[2])).unwrap(),
                    "1"=>known(Value::NONE).unwrap(),
                    "2"=>entry(f[2].into(),false),
                    _=>known(Value::str("\0")).unwrap()
                });
            }
            let result=if native { lower_native(plan,pairs) } else { lower(plan,pairs) };
            emit(dst,"dataset",native as u64,fields,result.map(|e|e.js));
        }
    }
}
