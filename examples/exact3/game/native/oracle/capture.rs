#[derive(Clone)]struct Span{start:u32,end:u32}
#[derive(Clone)]enum GpuCommand{
    BeginRenderPass(()),Draw(Span,Span),DrawIndexed(Span,i32,Span),DrawIndirect(u32,u32),DrawIndexedIndirect(u32,u32),Other
}
// WORK
fn record(commands:&[GpuCommand]){
    let work=RenderWorkload::count(commands);
    print!("work");
    for c in commands{
        let (kind,a,b,c,d)=match c{
            GpuCommand::BeginRenderPass(_)=>(1,0,0,0,0),
            GpuCommand::Draw(a,b)=>(2,a.start,a.end,b.start,b.end),
            GpuCommand::DrawIndexed(a,_,b)=>(3,a.start,a.end,b.start,b.end),
            GpuCommand::DrawIndirect(..)|GpuCommand::DrawIndexedIndirect(..)=>(4,0,0,0,0),
            _=>(0,0,0,0,0)
        };
        print!(" {kind},{a},{b},{c},{d}");
    }
    let (i,v)=(work.direct_indices,work.direct_vertices);
    println!(" {} {} {} {} {} {} {}",work.render_passes,work.draws,i as u64,i>>64,v as u64,v>>64,work.indirect_draws);
}
fn main(){
    use GpuCommand::*;
    let span=|start,end|Span{start,end};
    let buffer=1;
    let pass=|_|BeginRenderPass(());
    let mut commands=vec![Other,
        // FIXTURE
    ];
    record(&commands);
    let orig=commands.clone();
    commands[3]=DrawIndexed(span(4,10),-2,span(2,3));
    record(&commands);
    commands=orig;
    commands[6]=Draw(span(0,0),span(0,0));
    record(&commands);
    record(&[]);
    for n in [0,1,42,65536,u32::MAX]{
        let mut cmds=vec![];
        for _ in 0..4{
            cmds.push(Draw(span(0,n),span(0,n)));
            cmds.push(DrawIndexed(span(1,n),-7,span(0,n)));
            cmds.push(Draw(span(2,1),span(3,5)));
        }
        record(&cmds);
    }
}
