use crate::cx::LowerCx;
use contract_syntax::Node;

pub fn add(pool:&mut Vec<u8>, bytes:&[u8])->u32 {
    let at=u32::try_from(pool.len()).unwrap();
    pool.extend(u32::try_from(bytes.len()).unwrap().to_le_bytes());
    pool.extend(bytes);
    at
}

pub fn text(data:&[u8],id:u32)->&str {
    let b=&data[id as usize..];
    let len=u32::from_le_bytes(b[..4].try_into().unwrap()) as usize;
    std::str::from_utf8(&b[4..4+len]).unwrap()
}

fn keys<'a>(pool:&mut Vec<u8>, names:impl Iterator<Item=&'a String>)->u32 {
    let mut list=vec![];
    for s in names {add(&mut list,s.as_bytes());}
    add(pool,&list)
}

pub fn views(cx:&LowerCx)->(Vec<u8>,Vec<u32>) {
    let mut pool=vec![];
    let mut rows=vec![];
    for (i,(tag,v)) in cx.declared_views.iter().enumerate() {
        let i=u32::try_from(i).unwrap();
        rows.extend([add(&mut pool,tag.as_bytes()),add(&mut pool,v.extension.as_bytes()),
            keys(&mut pool,v.props.keys()),i,i,keys(&mut pool,v.events.keys())]);
    }
    (pool,rows)
}

pub fn tags<'a>(data:&mut Vec<u8>, nodes:impl Iterator<Item=&'a Node>)->Vec<u32> {
    nodes.map(|node| match node {
        Node::Element{tag,..}=>add(data,tag.as_bytes()),
        _=>add(data,b""),
    }).collect()
}
