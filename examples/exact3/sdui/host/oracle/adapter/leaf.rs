use crate::k;
use exact_sdui_wire::{NodeAttr, WireError, WireNode};
use super::bridge::{span, try_put, error, finish, count};

pub fn encode_sdv1(scene:&LeafVectorScene)->Result<Vec<u8>,WireError> {
    count(scene.vector_wire.len())?;
    count(scene.runs.len().checked_mul(7).ok_or(WireError::BudgetExceeded)?)?;
    let mut rows=vec![];
    let mut data=vec![];
    for r in &scene.runs {
        rows.extend([r.x,r.y,r.width,r.height,r.font_size_pt].map(|f| f.to_bits() as u64));
        rows.push(r.flags as u64);
        rows.push(try_put(&mut data,r.text.as_bytes())?);
    }
    let mut buf=vec![0;MAX_SDV1_BYTES];
    let status=k::sh_sdv_encode(scene.width.to_bits(),scene.height.to_bits(),&scene.vector_wire,&data,&rows,&mut buf).unwrap();
    finish(buf,status)
}
pub fn decode_sdv1(bytes:&[u8])->Result<LeafVectorScene,WireError> {
    count(bytes.len())?;
    let mut t=[0;4+MAX_SDV1_RUNS*7];
    error(k::sh_sdv_decode(bytes,&mut t).unwrap())?;
    let f=|x:u64|f32::from_bits(x as u32);
    Ok(LeafVectorScene{
        width:f(t[0]),height:f(t[1]),vector_wire:span(bytes,t[2]).to_vec(),
        runs:t[4..].chunks_exact(7).take(t[3] as usize).map(|a|LeafTextRun{
            x:f(a[0]),y:f(a[1]),width:f(a[2]),height:f(a[3]),font_size_pt:f(a[4]),
            flags:a[5] as _,text:String::from_utf8(span(bytes,a[6]).to_vec()).unwrap(),
        }).collect()
    })
}
pub fn lower_math_leaf(ast:&[u8],pt:f32,bold:bool)->Result<Vec<u8>,WireError> {
    let mut b=vec![0;MAX_SDV1_BYTES];
    count(ast.len())?;
    let status=k::sh_math(ast,pt,bold,&mut b).unwrap();
    finish(b,status)
}
pub fn lower_diagram_leaf(wire:&[u8],spec:Option<&[u8]>)->Result<Vec<u8>,WireError> {
    let mut b=vec![0;MAX_SDV1_BYTES];
    count(wire.len())?;
    count(spec.unwrap_or_default().len())?;
    let status=k::sh_diagram(wire,spec.unwrap_or_default(),spec.is_some(),&mut b).unwrap();
    finish(b,status)
}
pub fn lower_node_leaf_scene(node:&WireNode,pt:f32)->Result<Vec<u8>,WireError> {
    let mut data=vec![];
    let mut attrs=vec![];
    for a in &node.attrs {
        let (tag,v)=match a {
            NodeAttr::MathAst(v)=>(1,v), NodeAttr::VectorScene(v)=>(2,v),
            NodeAttr::DiagramSpec(v)=>(3,v), _=>continue,
        };
        attrs.extend([tag,try_put(&mut data,v)?]);
    }
    let mut b=vec![0;MAX_SDV1_BYTES];
    let status=k::sh_leaf(node.kind as u32,&attrs,&data,pt,&mut b).unwrap();
    finish(b,status)
}
