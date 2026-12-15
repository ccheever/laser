// Marshal Data declarations without reading any value bytes.
#[derive(Default)]
struct Declaration {
    nodes: Vec<u32>,
    fields: Vec<&'static str>,
}

impl Declaration {
    fn push(&mut self, kind: u32, arg: u32, field:&'static str) -> usize {
        let start = self.nodes.len();
        self.nodes.extend([kind,arg,0]);
        self.fields.push(field);
        start
    }

    fn emit(&mut self, shape:&data::Shape, field:&'static str) {
        use data::Shape::*;
        let (kind, arg)=match shape {
            Bool=>(0,0), U8=>(1,0), U16=>(2,0), U32=>(3,0), U64=>(4,0),
            I8=>(5,0), I16=>(6,0), I32=>(7,0), I64=>(8,0), F32=>(9,0), F64=>(10,0),
            Str(n)=>(11,n.0), Seq(_,n)=>(12,n.0), Array(_,n)=>(13,*n),
            Option(_)=>(14,0), Record(_)=>(15,0), Enum(_)=>(16,0),
        };
        let start=self.push(kind,arg,field);
        match shape {
            Seq(v,_) | Array(v,_) | Option(v) => self.emit(v,""),
            Record(record) => for f in &record.fields { self.emit(&f.shape,f.name); },
            Enum(e) => for v in &e.variants {
                let at=self.push(17,v.tag,"");
                for f in &v.fields { self.emit(&f.shape,f.name); }
                self.nodes[at+2]=self.nodes.len().try_into().unwrap();
            },
            _=>{}
        }
        self.nodes[start+2]=self.nodes.len().try_into().unwrap();
    }
}

fn publication_limit(shape:&data::Shape,bytes:&[u8])->Option<PublicationRefusal> {
    let mut d=Declaration::default();
    d.emit(shape,"");
    let mut stack=vec![0u32;d.fields.len()*4];
    let r=crate::gc::gc_publish_limit(&d.nodes,bytes,&mut stack).unwrap();
    if r.unit_code==4 { return None; }
    assert!(r.unit_code<4);
    // A named field may have an empty name. Only a record or variant
    // appends a component, and the separator depends on the path so far.
    let mut path=String::new();
    let mut parent=None;
    for (i,(&name,node)) in d.fields.iter().zip(d.nodes.chunks_exact(3)).enumerate() {
        if i*3>r.node as usize {break;}
        if node[2]<=r.node {continue;}
        if matches!(parent,Some(15|17)) {
            if !path.is_empty() {path.push('.');}
            path.push_str(name);
        }
        parent=Some(node[0]);
    }
    let path=if path.is_empty() {"<value>"} else {&path};
    Some(PublicationRefusal(path.into(),r.actual,r.limit,r.unit_code as u8))
}
