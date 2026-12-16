use contract_syntax::{Expr,Node};
include!("counts.rs");
include!("tree_adapter.rs");
mod k { include!("abi/tree.rs"); }

fn main() {
    let mut views = vec![
        "    view", "    time", "    text text=\"test\"", "    text \"one\"",
        "    link href=\"/\"", "    text title href=\"/departures\"",
        "    text \"Departure \":\n      time datetime=120000 format=\"date-full\"",
        "    text \"See \":\n      text title href=\"/departures\"",
        "    text:\n      if true:\n        text title\n      else:\n        text title",
        "    match some(1):\n      case some(x):\n        link href=\"/\"\n      case none:\n        text title",
        "    if true:\n      text title href=\"/\"\n      text title href=\"/\"\n    else:\n      view",
        "    if true:\n      view\n    else:\n      text title href=\"/\"\n      text title href=\"/\"",
        "    for x in items key=x:\n      view",
        "    for x in items key=x:\n      text title href=\"/\"",
        "    for x in [] key=x:\n      text title href=\"/\"",
        "    for x in [1] key=x:\n      text title href=\"/\"",
        "    for x in [1,2,3] key=x:\n      text title href=\"/\"",
        "    text:\n      for n in [1, 2] key=n:\n        time",
    ];
    let mut bodies=vec![Vec::new()];
    for view in views.drain(..) {
        let src=format!("component Card:\n  view:\n{view}\n");
        let file=contract_syntax::parse(&src).expect(&src);
        bodies.push(file.components[0].view.clone());
    }
    let mut seed=1729_u32;
    let sweep=std::env::args().nth(1).is_some();
    let limit=if sweep {1_000_000} else {bodies.len()+24};
    for i in 0..limit {
        let mut parts=vec![];
        let nodes=if i<bodies.len() { &bodies[i] } else {
            for _ in 0..(1+seed%5) {
                seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
                parts.extend(bodies[(seed as usize>>8)%bodies.len()].iter().cloned());
            }
            &parts
        };
        let mut events=vec![];
        snapshot_events(nodes,&mut events);
        let expected=(count(nodes) | (links(nodes)<<8)) as u32;
        if sweep {
            assert_eq!(k::cli_snapshot_tree(&events).unwrap(),expected,"{i}: {events:?}");
        } else {
            println!("{}\t{}",events.iter().map(|x| format!("{x:02x}")).collect::<String>(),expected);
        }
    }
    if sweep {println!("{limit}");}
}
