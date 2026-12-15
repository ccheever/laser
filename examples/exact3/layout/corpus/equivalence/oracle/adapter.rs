fn structure(node:&Node)->Vec<i32>{
    let(mut rows,mut p,mut x,mut text)=(vec![],vec![],vec![],vec![]);
    outline(node,0,&mut rows,&mut p,&mut x,&mut text);
    let n=rows.len()/6;
    let mut out=vec![0;4+5*n];
    let mut work=vec![0;11*n];
    let size=crate::lc::lc_eq_structure(&rows,&p,&x,&text,&mut work,&mut out).unwrap();
    assert_eq!(size,out.len() as i64);
    out
}

fn rewrite(node:&mut Node,mirror:bool,root:bool)->usize{
    let (tag,x,y,p)=box_input(node);
    let mut out=vec![0;(node.properties.len()+1)*4];
    let n=crate::lc::lc_eq_box(&p,tag,x,y,mirror,root,&mut out).unwrap();
    let mut changed=0;
    if n!=0||mirror {
        let props=out[..usize::try_from(n).unwrap()].chunks_exact(4).map(|v|{
            if v[0]==-1{node.properties[v[1] as usize].clone()}
            else{crate::lc_generator::unpack(v[0],v[1],v[2],v[3],&[])}
        }).collect();
        node.properties=props;
        changed=1;
    }
    for child in &mut node.children{changed+=rewrite(child,mirror,false);}
    changed
}
pub(super) fn mirror(node:&mut Node,root:bool){rewrite(node,true,root);}
fn swap_box_sizing(node:&mut Node)->usize{rewrite(node,false,true)}

fn attach_spans(n:&mut Node,plan:&[i32],map:&mut Vec<usize>,owners:&mut Vec<(usize,usize)>){
    let index=map.len();
    let row=&plan[4+index*5..];
    map.push(row[0] as usize);
    if row[1]>=0 {owners.push((index,row[1] as usize));}
    for c in &mut n.children{attach_spans(c,plan,map,owners);}
    if row[1]>=0 {
        n.children.insert(0,Node{element:Element::Span,text:std::mem::take(&mut n.text),..Node::default()});
    }
}
fn wrap_text(n:&mut Node,map:&mut Vec<usize>,next:&mut usize,owners:&mut Vec<(usize,usize)>)->usize{
    let plan=structure(n);
    attach_spans(n,&plan,map,owners);
    *next=map.len()+plan[1] as usize;
    plan[1] as usize
}
fn identity(n:usize)->Vec<usize>{(0..n).collect()}

fn first_difference(original:&Frames,rewritten:&Frames,map:&[usize])->Result<(),String>{
    let mut result=[0;2];
    let ids:Vec<_>=map.iter().map(|i|i32::try_from(*i).unwrap_or(-1)).collect();
    let status=crate::lc::lc_eq_first(&frame_tape(original),&frame_tape(rewritten),&ids,&mut result).unwrap();
    if status==0{return Ok(());}
    let index=result[0] as usize;
    let frame=&original[index];
    let other=&rewritten[map[index]];
    let field=["","presence","border box","scrollport","scroll extent","text lines","column fragments","inline pieces"][status as usize];
    Err(format!("box {index} {field}: {frame:?} became {other:?}"))
}
