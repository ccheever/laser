struct TrialNode { node_type:u8, surface:Option<usize> }
struct TrialSurface { name:usize }
struct TrialPlan<'a> { nodes:Vec<TrialNode>, names:Vec<&'a str> }
impl<'a> TrialPlan<'a> {
    fn surface(&self,i:usize)->TrialSurface { TrialSurface{name:i} }
    fn str(&self,i:usize)->&'a str { self.names[i] }
}
fn stock_surface<'a>(input:&[(u8,&'a str)],drawers:&[&str],has_undrawn:bool)->Option<&'a str>{
    let plan=TrialPlan{
        nodes:input.iter().enumerate().map(|(i,&(node_type,name))|
            TrialNode{node_type,surface:(!name.is_empty()).then_some(i)}).collect(),
        names:input.iter().map(|p|p.1).collect(),
    };
    // ORIGINAL SURFACE LOOP
    None
}

fn surfaces()->usize {
    let canvas=exact_schema::NodeType::Canvas as u8;
    let mut state=0x5af23692e8cd963bu64;
    let mut pick=|n:usize| {
        state=state.wrapping_mul(6364136223846793005).wrapping_add(1);
        (state>>32) as usize%n
    };
    let choices=["","a","a\0","é","☀","0","e\u{301}","🚀","tile","til"];
    let mut compared=0;
    for i in 0..1_000_000 {
        let mut text=Vec::new();
        let mut names=Vec::new();
        let mut drawers=Vec::new();
        for _ in 0..pick(7) {
            let name=choices[pick(choices.len())];
            names.push(k_canvas::AppleSpan{start:text.len() as u32,len:name.len() as u32});
            text.extend_from_slice(name.as_bytes());
            drawers.push(name);
        }
        let nodes=(0..pick(12)).map(|_| {
            let tag=if pick(2)==0 {canvas} else {pick(256) as u8};
            (tag,choices[pick(choices.len())])
        }).collect::<Vec<_>>();
        let kinds=nodes.iter().map(|p|p.0).collect::<Vec<_>>();
        let undrawn=i%2==0;
        let rust=stock_surface(&nodes,&drawers,undrawn);
        let mut requested=Vec::new();
        let actual=admission::surfaces(&kinds,canvas,&names,&text,undrawn,|idx| {
            requested.push(idx);
            nodes[idx].1
        });
        assert_eq!(actual,rust,"case {i} nodes {nodes:?} drawers {drawers:?}");
        let mut expected=Vec::new();
        for (idx,&(tag,name)) in nodes.iter().enumerate(){
            if tag!=canvas {continue}
            expected.push(idx);
            if Some(name)==rust {break}
        }
        assert_eq!(requested,expected,"loans {i} nodes {nodes:?} drawers {drawers:?}");
        compared+=1;
    }
    compared
}
