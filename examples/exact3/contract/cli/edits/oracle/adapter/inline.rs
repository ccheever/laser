// One lossless projection of the parser fields consumed by migration.
// All rows use an exclusive subtree end, including empty nodes.
#[derive(Default)]
struct AstLoan { bytes:Vec<u8>, rows:Vec<u32> }
impl AstLoan {
    fn begin(&mut self,tag:u32,text:&str,span:Span)->usize{
        let p=self.rows.len();
        self.rows.extend([tag,u32::try_from(self.bytes.len()).unwrap(),u32::try_from(text.len()).unwrap(),
            span.line,span.col,span.end_col,0,0,0]);
        self.bytes.extend_from_slice(text.as_bytes());
        p
    }
    fn close(&mut self,p:usize){
        self.rows[p+6]=u32::try_from(self.rows.len()/9).unwrap();
    }
    fn value(&mut self,expr:&Expr) {
        let span=expr.span();
        let start=self.rows.len();
        match expr {
            Expr::Str(s,_)=>{self.begin(6,s,span);}
            Expr::Template(parts,_)=>{
                self.begin(7,"",span);
                for part in parts {
                    let p=match part{
                        TemplatePart::Text(s)=>self.begin(8,s,span),
                        TemplatePart::Expr(_)=>self.begin(12,"",span),
                    };
                    self.close(p);
                }
            }
            Expr::Number(x,_)=>{
                self.begin(9,"",span);
                self.rows[start+1]=x.to_bits() as u32;
                self.rows[start+2]=(x.to_bits()>>32)as u32;
            }
            Expr::Bool(..)|Expr::None(_)=>{self.begin(10,"",span);}
            Expr::Ternary(_,yes,no,_)|Expr::Match{some:yes,none:no,..}=>{
                self.begin(11,"",span);
                self.value(yes);
                self.value(no);
            }
            Expr::EnumMatch{arms,..}=>{
                self.begin(11,"",span);
                for arm in arms {self.value(&arm.body)}
            }
            _=>{self.begin(12,"",span);}
        }
        self.close(start);
    }
    fn tree(&mut self,file:&File,node:&Node) {
        let (kind,tag,attrs):(u32,&str,&[Attr])=match node{
            Node::Element{tag,attrs,..}=>(1,tag,attrs),
            Node::WithStyle{attrs,..}|Node::Section{attrs,..}=>(2,"",attrs),
            Node::Use{..}|Node::Slot{..}|Node::Children{..}=>(3,"",&[]),
            _=>(4,"",&[]),
        };
        let p=self.begin(kind,tag,node.span());
        for a in attrs {
            let q=self.begin(5,&a.name,a.span);
            if let Some(end)=file.names.extents.get(&a.span){
                self.rows[q+7]=end.line;
                self.rows[q+8]=end.end_col;
            }
            self.value(&a.value);
            self.close(q);
        }
        for child in node.children(){self.tree(file,child)}
        self.close(p);
    }
    fn from_file(file:&File)->Self{
        let mut loan=Self::default();
        for style in &file.styles{
            for a in style.attrs.iter().chain(&style.reduced_motion){
                let p=loan.begin(0,&a.name,a.span);
                loan.close(p);
            }
        }
        for component in file.components.iter().chain(&file.members){
            for node in &component.view {loan.tree(file,node)}
        }
        loan
    }
}

fn inline(migrated:&str)->Result<Option<String>,SyntaxError>{
    let file=contract_syntax::parse_source_partial_raw(migrated,0).map_err(|mut p|p.errors.remove(0))?;
    let ast=AstLoan::from_file(&file);
    let (meta,bytes)=inline_bytes(migrated,&ast);
    let text=String::from_utf8(bytes).unwrap();
    match meta[0]{
        0=>Ok(None),
        1=>{contract_syntax::parse(&text)?;Ok(Some(text))}
        2=>Err(SyntaxError{id:"migrate-scoped-property",message:text,span:Span::at(meta[1],meta[2],meta[3],0)}),
        _=>unreachable!(),
    }
}

fn inline_bytes(migrated:&str,ast:&AstLoan)->([u32;4],Vec<u8>){
    let mut size=256usize;
    let mut meta=[0;4];
    let count=ast.rows.len()/9;
    let mut values=vec![0;count*6];
    let mut deps=vec![0;count*4+ast.bytes.len()];
    let mut stack=vec![0;migrated.len()+1];
    let mut reads=vec![0;ast.bytes.len()];
    let [mut sorted,mut left,mut ready,mut order]=std::array::from_fn(|_|vec![0;count]);
    loop{
        let [mut table,mut tmp,mut rep,mut dst]=std::array::from_fn(|_|vec![0;size]);
        let n=cli_k::editor::cli_edits_inline(migrated.as_bytes(),&ast.bytes,&ast.rows,&mut meta,
            &mut table,&mut tmp,&mut rep,&mut dst,&mut values,&mut reads,&mut deps,&mut stack,
            &mut sorted,&mut left,&mut ready,&mut order).unwrap();
        if n== -1 {let next=(size*2).min(u32::MAX as usize);assert!(next>size);size=next;continue}
        dst.truncate(usize::try_from(n).unwrap());
        return (meta,dst)
    }
}
