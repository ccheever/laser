from pathlib import Path

def apply(path):
    s=path.read_text()
    a=s.index('                let selected = match (')
    b=s.index('            }\n        }\n        dead',a)
    s=s[:a]+'''                let [kind,tag,value]=region_value(&constants,region);
                for (index,arm) in region.arms.iter().enumerate(){
                    if crate::web_k::web_bindings_dead_arm(kind,tag,value,index.try_into().unwrap()).unwrap(){
                        dead.insert(arm);
                    }
                }
'''+s[b:]
    s=s.replace('            let scope = Scope::default();\n            for region in &plan.regions {','            for region in &plan.regions {',1)
    path.write_text(s+'\n'+Path("oracle/adapter/selection.rs").read_text())
