fn main(){
    let a="entry%0.contract";
    let b="status 日";
    let c="one";
    let d="two";
    let (input,output,command,declaration)=(a,a,a,a);
    let (components,refused,kind,nodes,uses)=(7,3,b,7,5);
    let (e,error,why,text,after,line,declarations)=(a,a,a,a,a,a,a);
    let (status,name)=(a,b);
    let row=|id:u32,n:&[u64],s:String|{
        println!("{}",serde_json::json!([id,[a,b,c,d],n,s]));
    };
    row(0,&[],format!("{after}"));
    row(1,&[],format!("{error}\n"));
    row(2,&[],format!("{input}:{b}\n"));
    row(3,&[],format!("{output}: {b}\n"));
    row(4,&[],format!("contract: {e}\n"));
    row(5,&[],format!("contract: stdout: {error}\n"));
    row(6,&[],format!("contract {a}: stdin: {b}\n"));
    row(7,&[],format!("import Contract\n\n{text}"));
    row(8,&[],format!("{a}{b}\n"));
    row(9,&[],format!("{command}: wrote {b}\n"));
    row(10,&[],format!("{a}: ok\n"));
    row(11,&[],format!("contract check: `--fix` cannot be combined with `--stdin`\n"));
    row(12,&[],format!("contract check --fix: {e}\n"));
    row(13,&[nodes],format!("{status}: {name} ({nodes} nodes)\n"));
    row(14,&[],format!("  [{a}] {b}\n"));
    let what=format!("{b}={c}");
    row(20,&[],format!("gallery: {a} · {what}: can't place: {d}\n"));
    row(21,&[],format!("gallery: {a} · first values: can't place: {b}\n"));
    row(22,&[components,13,refused],format!("gallery: {components} components, 13 cells ({refused} refused) -> {a}\n"));
    row(23,&[],format!("gallery: {why}\n"));
    row(30,&[],format!("{a}:\n"));
    row(31,&[],format!("  {line}\n"));
    row(32,&[],format!("{input}: every file names what it uses\n"));
    for count in [1,2]{
        let are=if count==1{"is"}else{"are"};
        row(33,&[count],format!("{input}: every file it reaches names what it uses; {b} beside it {are} not reached from it (another entry, or a file it uses nothing from)\n"));
        let first=format!("{a} warning [lower-symbol-platform] blank");
        row(62,&[count],contract::web_only_line(&first,count as usize)+"\n");
    }
    row(34,&[],format!("types: {output} is missing or stale; run contract types {b} -o {output}\n"));
    row(35,&[],format!("types: {output} is current\n"));
    let newer=std::path::PathBuf::from(a);
    STALE_WARNING
    row(36,&[],format!("{stale}\n"));
    row(40,&[],"[]\n".into());
    row(41,&[],"Package preflight passed.\n".into());
    row(42,&[],format!("{a}{b} [{c}] {d}\n"));
    row(50,&[nodes,333],format!("{input}: entry {kind}, {nodes} nodes, 333 bytes\n"));
    row(51,&[0,1,2,3,4,5,u64::MAX],format!("{input}: 0 slots, 1 derives, 2 resources, 3 actions, 4 nodes, 5 regions, {} bytes\n",u64::MAX));
    row(52,&[],format!("  own plan code by component (shared bodies counted per use): {a}\n"));
    for instances in [1,2] {
        row(53,&[21,instances],format!("{a}: 21 B ({instances} instance{})",if instances==1{""}else{"s"}));
    }
    row(54,&[],format!("  nodes by component, inlined uses included: {a}\n"));
    row(55,&[nodes,uses],format!("{a} {nodes} ({uses}×)"));
    row(56,&[],format!("{declaration}: regenerated, since a source's signature changed (the types app.ts imports)\n"));
    row(57,&[],format!("app.json declares no widget `{a}`; its kinds are {b}"));
    row(58,&[],format!("[{a}]\n"));
    row(59,&[],format!("stdin: {a}"));
    row(60,&[],"widget entries do not support TypeScript data modules".into());
    row(61,&[],"TypeScript native driver unavailable; set `EXACT_TS_TOOLS_DIR` to the directory containing bin/exact-ts-build".into());
}
