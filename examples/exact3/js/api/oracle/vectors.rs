use exact_js_api::*;
fn main(){
    let mut names:Vec<_>=EXECUTION_MODE_GLOBALS.iter().map(|r|r.name).collect();
    names.extend(["","url","process\x00","é","clear"]);
    for (i,name) in names.iter().enumerate(){
        println!("\n@export_abi\npub fn test_ja_mode_{i}() -> bool:\n\tfacets no_gc, fuel");
        let text:String=name.bytes().map(|b|format!("\\x{b:02x}")).collect();
        if i<EXECUTION_MODE_GLOBALS.len(){
            let row=EXECUTION_MODE_GLOBALS[i];
            let policy=[row.stateless,row.actor,row.build_bake,row.driven_verify_stateless,row.driven_verify_actor].iter().enumerate().fold(0u64,|x,(i,v)|x|((*v as u64)<<(8*i)));
            println!("\tif ja_policy({i})!={policy}: return false");
            for (index,scrub) in [(i,false)].into_iter().chain(SCRUBBED_WEB_WORKER_GLOBALS.iter().position(|s|s==name).map(|p|(p,true))){
                println!("\tvar buf{scrub}: FixedArray[u8, 24]=fixed_new()\n\tif ja_name(row: {index}, scrub: {scrub}, edit dst: buf{scrub}.as_mut_slice())!={}: return false",name.len());
                for (j,b) in name.bytes().enumerate(){println!("\tif buf{scrub}[{j}]!={b}: return false");}
            }
        }
        use ExecutionMode::*;
        for mode in [StatelessCall,StatefulActor,BuildBake,DrivenVerify]{
            for actor in [false,true]{
                println!("\tif ja_global_access(name: b\"{text}\", mode: {}, actor: {actor})!={}: return false",mode as u32,global_access(name,mode,actor) as u32);
            }
        }
        println!("\treturn true");
    }
}
