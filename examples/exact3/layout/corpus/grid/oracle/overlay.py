from families import *
import runpy

plan=runpy.run_path('grid/oracle/domains.py')['plan']
trees=[
    ('grid_block_constraint','controls','let mut root =','root','cases',40),
    ('grid_span_limits','cases','let root = Node::default()','root','cases',42),
    ('grid_stretch','controls','let mut root = root.clone();','root','cases',300),
]

def custom(m,s,record,native):
    if m=='grid_static_rtl':
        if native:
            s=s.replace('#[derive(Clone, Copy)]\nstruct Round','#[derive(Clone, Copy, PartialEq)]\nstruct Round')
        if record:
            # The untouched helper computes expected coordinates from frames.
            i=s.index('cases.push((',s.index('let round = Round'))
            s=s[:i]+'''let j=cases.len() as i32;
            let grid=[j-720,10-j,16191+j%5,7636+j%7];
            let bounds=[45,56,width as i32,height as i32];
            let mut frames=vec![None,Some(crate::geometry::Frame::new(grid,[0;2],None)),None,Some(crate::geometry::Frame::new(bounds,[0;2],None))];
            rectangle_alone(round,&mut frames);
            let flags=[direction as i32,round.contains as i32,round.odd,round.area as i32,round.centre as i32,round.safe as i32];
            println!("{}",serde_json::json!(["rect",flags,grid,bounds,frames[3].as_ref().unwrap().rect]));
            '''+s[i:]
        else:
            i=s.index('let px =',s.index('fn rectangle_alone('))
            s=s[:i]+'''let grid=frames[1].as_ref().unwrap().rect;
    let flags=[round.direction as i32,round.contains as i32,round.odd,round.area as i32,round.centre as i32,round.safe as i32];
    let child=&mut frames[3].as_mut().unwrap().rect;
    assert!(crate::lc::lc_grid_rectangle(&flags,&grid,child).unwrap());'''+s[s.index('\n}',i):]
    if m=='grid_block_constraint' and not record:
        a=s.index('let item = if ratio')
        b=s.index('for lc_params in ',a)
        s=s[:a]+s[b:]
    if m=='grid_stretch' and not record:
        a=s.index('let tracks = Template')
        s=s[:a]+s[s.index('for sparse in ',a):]
    if m=='grid_span_limits' and not record:
        a=s.index('let single = |row')
        s=s[:a]+'''let mut tape=[0;256];
            let n=crate::lc::lc_grid_tree(1,cases.len() as u32,&mut tape).unwrap();
            let root=crate::lc_generator::read(&tape[..usize::try_from(n).unwrap()],&mut 0);
            '''+s[s.index('cases.push(',a):]
    return replace_trees('grid',trees,m,s,record,native)

def install(src,original):
    install_group(src,original,'grid',plan,custom)
