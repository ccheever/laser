// Marshal the build's live Data declarations, including member identity.
// Shape comparison and diagnostics consume the same preorder as limits.
#[derive(Default)]
struct Declaration {
    nodes: Vec<u32>,
    fields: Vec<crate::gc::GcLooksField>,
    names: Vec<u8>,
}

impl Declaration {
    fn push(&mut self, kind: u32, arg: u32, field:&str, tag:u32, id:u64, ty:&str) -> usize {
        let start = self.nodes.len();
        self.nodes.extend([kind,arg,0]);
        self.fields.push(crate::gc::GcLooksField {
            id,tag,first:self.names.len().try_into().unwrap(),
            size:field.len().try_into().unwrap(),type_size:ty.len().try_into().unwrap()
        });
        self.names.extend_from_slice(field.as_bytes());
        self.names.extend_from_slice(ty.as_bytes());
        start
    }

    fn emit(&mut self, shape:&data::Shape, field:&str, tag:u32) {
        use data::Shape::*;
        let (kind, arg)=match shape {
            Bool=>(0,0), U8=>(1,0), U16=>(2,0), U32=>(3,0), U64=>(4,0),
            I8=>(5,0), I16=>(6,0), I32=>(7,0), I64=>(8,0), F32=>(9,0), F64=>(10,0),
            Str(n)=>(11,n.0), Seq(_,n)=>(12,n.0), Array(_,n)=>(13,*n),
            Option(_)=>(14,0), Record(_)=>(15,0), Enum(_)=>(16,0),
        };
        let (id,ty)=match shape {
            Record(r)=>(r.id,r.name), Enum(e)=>(e.id,e.name), _=>(0,""),
        };
        let start=self.push(kind,arg,field,tag,id,ty);
        match shape {
            Seq(v,_) | Array(v,_) | Option(v) => self.emit(v,"",0),
            Record(record) => for f in &record.fields { self.emit(&f.shape,f.name,f.tag); },
            Enum(e) => for v in &e.variants {
                let at=self.push(17,v.tag,"",0,0,v.name);
                for f in &v.fields { self.emit(&f.shape,f.name,f.tag); }
                self.nodes[at+2]=self.nodes.len().try_into().unwrap();
            },
            _=>{}
        }
        self.nodes[start+2]=self.nodes.len().try_into().unwrap();
    }
}

fn publication_limit(shape:&data::Shape,bytes:&[u8])->Option<PublicationRefusal> {
    let mut d=Declaration::default();
    d.emit(shape,"",0);
    let mut stack=vec![0u32;d.fields.len()*4];
    let r=crate::gc::gc_publish_limit(&d.nodes,bytes,&mut stack).unwrap();
    if r.unit_code==4 { return None; }
    assert!(r.unit_code<4);
    let mut path=vec![0;7+d.names.len()+d.fields.len()];
    let n=crate::gc::gc_looks_refusal_path(&d.nodes,&d.fields,&d.names,r.node,&mut path).unwrap();
    let path=std::str::from_utf8(&path[..n as usize]).unwrap();
    Some(PublicationRefusal(path.into(),r.actual,r.limit,r.unit_code as u8))
}

fn same_shape(published:&data::Shape, requested:&data::Shape)->bool {
    let mut a=Declaration::default();
    let mut b=Declaration::default();
    a.emit(published,"",0);
    b.emit(requested,"",0);
    crate::gc::gc_looks_shape_equal(&a.nodes,&a.fields,&a.names,&b.nodes,&b.fields,&b.names).unwrap()
}
