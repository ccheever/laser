// This executable only calls public Rust APIs. Run the same source against
// stock and adapted crates, comparing complete plan bytes and write sites.
use contract_lower::{LoweredPlan,tags::style};
use contract_syntax::{ModuleDecl,ModuleKind,Span};

fn ordinary(name:&str,src:&str) {
    let mut file=contract_syntax::parse(src).unwrap_or_else(|e|panic!("{name}: {e:?}"));
    if name=="local" {
        file.modules.push(ModuleDecl{name:"beep".into(),declared:"beep".into(),
            package:"local/sound".into(),extension:"sound".into(),kind:ModuleKind::Send,
            options:vec![],words:vec![],answers:None,args:vec![],raised:String::new(),hold:0,
            budget:0,handler:None,live:false,request:String::new(),sync:None,data_only:false,
            imported:true,view_only:false,substitute:String::new(),span:Span::default()});
    }
    let checked=contract_types::check_all_expanded(&file,true,style,None).unwrap_or_else(|e|panic!("{name}: {e:?}"));
    let analysis=contract_analyze::check(&checked).unwrap_or_else(|e|panic!("{name}: {e:?}"));
    if name=="shared" {
        assert!(!checked.expanded.thunks.is_empty());
        let plan=contract_lower::lower_inline(&checked,&analysis,None).unwrap();
        println!("{name} {:02x?}",plan.encode());
        return;
    }
    let (plan,sites)=contract_lower::lower_with_collection_port_mapped(&checked,&analysis,None)
        .unwrap_or_else(|e|panic!("{name}: {e:?}"));
    let bytes=match plan {
        LoweredPlan::Ordinary(p)=>p.encode(),
        LoweredPlan::Collection(_,bytes)=>bytes,
    };
    println!("{name} {:?} {bytes:02x?}",sites.writes);
}

fn main() {
    // A checked literal, an inlined function and another literal share
    // the same pool. Check offsets as well as bytes across both writers.
    let source=r#"fn one() -> number = 1
assert 2 === 1
assert one() === 1
assert (true ? one() : 2) === 2
assert (true ? one() : 2) === 1
component App:
  view:
    text "ok"
"#;
    let file=contract_syntax::parse(source).unwrap();
    let checked=contract_types::check(&file,style).unwrap();
    let (plan,items)=contract_lower::compile_assert_plan(&checked).unwrap().unwrap();
    let bodies:Vec<_>=items.iter().flat_map(|item| [item.lhs,item.rhs.unwrap()])
        .map(|code|(code.offset,code.len,plan.code(code))).collect();
    println!("pool {bodies:?}");
    // Exercise the private sort-direction diagnostic after admission.
    let valid="assert sortBy([3,1], x => x, \"desc\") === [3,1]\ncomponent App:\n  view:\n    text \"ok\"\n";
    let file=contract_syntax::parse(valid).unwrap();
    let invalid=contract_syntax::parse(&valid.replace("desc","DESC")).unwrap();
    let mut checked=contract_types::check(&file,style).unwrap();
    checked.file=&invalid;
    let errors=contract_lower::compile_assert_plan(&checked).err().unwrap();
    println!("sort {errors:?}");
    // Replace one checked side to make compilation refuse after inference.
    // Exercise cleanup after each arm and a failed nested ternary.
    for (name,side) in [("left","true ? missingLeft : 0"),
                        ("right","true ? 0 : missingRight"),
                        ("nested","true ? (false ? 0 : missingInner) : 0")] {
        let broken=contract_syntax::parse(&format!("assert ({side}) === 0\ncomponent App:\n  view:\n    text \"ok\"\n")).unwrap();
        let mut job=contract_types::check(&file,style).unwrap();
        job.file=&broken;
        let errors=contract_lower::compile_assert_plan(&job).err().unwrap();
        assert!(!errors.is_empty());
        println!("ternary-{name} {errors:?}");
    }
    ordinary("actions",r#"type Point = { value: number }
component App:
  state first = 0
  state second = 4
  action set:
    first = 3
  action bump:
    if second > 0:
      second = second + 1
    observe("bumped", Point(value=first))
  view:
    text "ok"
"#);
    ordinary("activity",r#"type Handle = { id: string }
type State = { count: number }
component App:
  mutation started as shape Handle
  action go:
    if !pending(started):
      send started = startActivity("activity", State(count=1))
  view:
    text "ok"
"#);
    ordinary("local","component App:\n  action play:\n    beep()\n  view:\n    text \"ok\"\n");
    ordinary("origin",include_str!("origin.txt"));
    ordinary("shared",r#"component App
  state base = 1
  view
    column
      Row(n=base + 1)
      Row(n=base + 2)
component Row
  props
    n: number
  derive doubled = n * 2
  view
    row
      text `${doubled}`
      text `${doubled + 1}`
"#);
    ordinary("canvas",r#"component App
  state count = 0
  action buy(seed: string)
    count = count + 1
    postMessage(`buy ${seed}`, "world")
  view
    column
      canvas surface=world() width=200 height=200
      button press=buy("carrot")
        text "Buy"
"#);
    let file=contract_syntax::parse(r#"fn inc(n: number) -> number = n + 1
fn twice(n: number) -> number = inc(n) + inc(n)
fn choose(n: number) -> number = true ? (false ? 0 : n) : 2
assert twice(4) === 10
assert choose(7) + choose(8) === 15
assert (true ? (false ? parseId<Item, number>(7) : parseId<Item, string>("8")) : parseId<Item, number>(9)) === parseId<Item, string>("8")
assert [3,1].map((x, i) => x + i) === [3,2]
assert [1,2].map(x => [3,4].map((y,i) => x + y + i)) === [[4,6],[5,7]]
assert sortBy([3,1].filter(x => x > 0), (x,i) => i, "desc") === [1,3]
assert formatId(parseId<Item, number>(1)) === "1"
assert first([2,3]) === some(2)
assert (true ? parseId<Item, number>(1) : parseId<Item, string>("2")) === parseId<Item, string>("1")
component App:
  view:
    text "ok"
"#).unwrap();
    let checked=contract_types::check(&file,style).unwrap();
    let (plan,_)=contract_lower::compile_assert_plan(&checked).unwrap().unwrap();
    println!("asserts {:02x?}",plan.encode());
}
