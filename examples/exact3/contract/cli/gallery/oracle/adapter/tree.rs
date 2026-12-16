use contract_syntax::{BinOp, Component, Expr, File, Node, TemplatePart, TypeExpr};

// Syntax transport. Each row reserves its subtree end before visiting children.
pub struct Tree {
    pub words: Vec<u32>,
    pub strings: Vec<String>,
    pub text: Vec<u8>,
    pub offsets: Vec<u32>,
}

impl Tree {
    pub fn new(components: &[Component], file: Option<&File>) -> Self {
        let mut tree = Tree {
            words: vec![], strings: vec![String::new()], text: vec![], offsets: vec![0,0]
        };
        for s in ["image", "path", "d", "symbol:", "string", "number", "bool"] {
            tree.id(s);
        }
        if let Some(file)=file {
            for shape in &file.shapes {
                let name=tree.id(&shape.name);
                for f in &shape.fields {
                    let field=tree.id(&f.name);
                    let (base,depth)=tree.ty(Some(&f.ty));
                    tree.row(4,name,field,base,depth);
                }
            }
        }
        for c in components {
            let name=tree.id(&c.name);
            let pos=tree.row(1,name,0,0,0);
            for p in &c.props {
                let id=tree.id(&p.name);
                let (base,depth)=tree.ty(p.ty.as_ref());
                tree.row(3,id,base,depth,0);
            }
            tree.nodes(&c.view);
            tree.close(pos);
        }
        tree
    }

    pub fn id(&mut self,s:&str)->u32 {
        if let Some(i)=self.strings.iter().enumerate().skip(1).find(|(_,x)|*x==s).map(|(i,_)|i) {
            return i.try_into().unwrap();
        }
        self.text.extend_from_slice(s.as_bytes());
        self.offsets.push(self.text.len().try_into().unwrap());
        self.strings.push(s.to_owned());
        (self.strings.len()-1).try_into().unwrap()
    }

    fn ty(&mut self,mut ty:Option<&TypeExpr>)->(u32,u32) {
        let mut depth=0;
        while let Some(TypeExpr::List(t,_))=ty {
            depth+=1;
            ty=Some(t);
        }
        (match ty {
            Some(TypeExpr::Named(s,_))=>self.id(s),
            Some(TypeExpr::Enum(..))=>u32::MAX,
            _=>0,
        },depth)
    }

    fn row(&mut self,k:u32,a:u32,b:u32,c:u32,d:u32)->usize {
        let p=self.words.len();
        self.words.extend([k,(p+6).try_into().unwrap(),a,b,c,d]);
        p
    }

    fn close(&mut self,p:usize) {
        self.words[p+1]=self.words.len().try_into().unwrap();
    }

    fn expr(&mut self,e:&Expr) {
        let (k,a)=match e {
            Expr::Ident(n,_) => (10,self.id(n)),
            Expr::Str(n,_) => (11,self.id(n)),
            Expr::Number(..) => (12,0),
            Expr::Bool(..) => (13,0),
            Expr::Template(parts,_) => (14,parts.len().try_into().unwrap()),
            Expr::Ternary(..) => (16,0),
            Expr::Member(_,f,_) => (17,self.id(f)),
            Expr::Call(n,_,_) => (18,self.id(n)),
            Expr::Binary(BinOp::Eq,..) => (19,0),
            Expr::Binary(BinOp::Ne,..) => (20,0),
            Expr::Binary(BinOp::And|BinOp::Or,..) => (21,0),
            _ => (22,0),
        };
        let p=self.row(k,a,0,0,0);
        match e {
            Expr::Template(parts,_) => for part in parts {
                match part {
                    TemplatePart::Expr(e)=>self.expr(e),
                    TemplatePart::Text(t)=>{let id=self.id(t); self.row(15,id,0,0,0);}
                }
            },
            Expr::Binary(_,a,b,_)|Expr::Ternary(_,a,b,_) => {self.expr(a);self.expr(b);}
            Expr::Member(e,..)=>self.expr(e),
            Expr::Call(_,args,_)=>for arg in args {self.expr(arg);},
            _=>{}
        }
        self.close(p);
    }

    fn nodes(&mut self,nodes:&[Node]) {
        for n in nodes {
            match n {
                Node::Element{tag,positional,attrs,..}=>{
                    let t=self.id(tag);
                    let control=contract_syntax::payload_control(tag,attrs).map_or(0,|s|self.id(s));
                    for (i,e) in positional.iter().enumerate() {
                        let p=self.row(6,t,i.try_into().unwrap(),0,0);
                        self.expr(e);
                        self.close(p);
                    }
                    for attr in attrs {
                        use contract_lower::tags::AttrTarget;
                        use exact_kernel_style::generated::StyleCodec;
                        let a=self.id(&attr.name);
                        let key=contract_syntax::state::state_of(&attr.name)
                            .map_or(attr.name.as_str(),|(_,row)|row);
                        let mut codecs=0;
                        if let Some(AttrTarget::Styles(rows))=contract_lower::style_names::lookup(key) {
                            for r in rows {
                                codecs |= match r.codec() {
                                    StyleCodec::ColorValue|StyleCodec::KeywordColor|StyleCodec::Paint=>1,
                                    StyleCodec::Dimension=>2,
                                    _=>4,
                                };
                            }
                        }
                        let p=self.row(7,t,a,codecs,control);
                        self.expr(&attr.value);
                        self.close(p);
                    }
                }
                Node::Use{name,args,..}=>{
                    let t=self.id(name);
                    for arg in args {
                        let a=self.id(&arg.name);
                        let p=self.row(8,t,a,0,0);
                        self.expr(&arg.value);
                        self.close(p);
                    }
                }
                Node::When{cond,..}=>{
                    let p=self.row(5,0,0,0,0);
                    self.expr(cond);
                    self.close(p);
                }
                _=>{}
            }
            for (children,binds) in n.scoped_child_lists() {
                let start=self.words.len();
                for (i,b) in binds.iter().enumerate() {
                    let id=self.id(b);
                    let list=match n {
                        Node::Each{list:Expr::Ident(s,_),..} if i==0=>self.id(s),
                        _=>0,
                    };
                    self.row(2,id,list,0,0);
                }
                let stop=self.words.len();
                self.nodes(children);
                for p in (start..stop).step_by(6) {self.close(p);}
            }
        }
    }
}
