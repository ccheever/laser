use crate::{Attr, Expr, File, Node, Span, Token, TokenKind};

#[derive(Default)]
struct Document {
    owners: Vec<u32>,
    attrs: Vec<u32>,
    pos: Vec<u32>,
    tokens: Vec<u32>,
    text: Vec<u8>,
}

fn index(n: usize) -> u32 { n.try_into().unwrap() }

impl Document {
    fn string(&mut self, s: &str) -> [u32; 2] {
        let start = index(self.text.len());
        self.text.extend_from_slice(s.as_bytes());
        [start, index(self.text.len())]
    }

    fn ident(&mut self, expr: &Expr) -> [u32; 2] {
        if let Expr::Ident(s, _) = expr { self.string(s) } else { [u32::MAX; 2] }
    }

    fn attr(&mut self, file: &File, a: &Attr) {
        let [lo, hi] = self.string(&a.name);
        let (tag,[x,y],[z,w]) = match &a.value {
            Expr::Str(s,_) => (1,self.string(s),[0;2]),
            Expr::Number(n,_) => (2,[n.to_bits() as u32,(n.to_bits() >> 32) as u32],[0;2]),
            Expr::None(_) => (3,[0;2],[0;2]),
            Expr::Ident(s,_) => (4,self.string(s),[0;2]),
            Expr::Ternary(_,a,b,_) => (5,self.ident(a),self.ident(b)),
            _ => (0,[0;2],[0;2]),
        };
        let p = a.value.span();
        let last = file.names.expression(&a.value).map(|r| r.1).unwrap_or_default();
        self.attrs.extend([lo,hi,a.span.line,a.span.col,a.span.end_col,tag,x,y,z,w,
                           p.line,p.col,p.end_col,last.line,last.col,a.span.source_id]);
    }

    fn row(&mut self, file: &File, kind: u32, parent: u32, tag: &str, span: Span,
           attrs: &[Attr], positional: &[Expr]) -> u32 {
        let [lo,hi] = self.string(tag);
        let first = index(self.attrs.len());
        let pos = index(self.pos.len());
        for a in attrs { self.attr(file, a); }
        for e in positional { let p=e.span(); self.pos.extend([p.line,p.col]); }
        let row = index(self.owners.len());
        self.owners.extend([kind,parent,lo,hi,span.line,span.col,span.end_col,
                            first,index(self.attrs.len()),pos,index(self.pos.len())]);
        row
    }

    fn encode(file: &File, tokens: &[Token]) -> Self {
        let mut d = Self::default();
        for token in tokens {
            let kind = match token.kind {
                TokenKind::Newline=>6, TokenKind::Indent=>7, TokenKind::Dedent=>8,
                TokenKind::Eof=>9, TokenKind::Punct(",")=>10, TokenKind::Punct(":")=>11,
                _=>0,
            };
            let p=token.span;
            d.tokens.extend([p.line,p.col,p.end_col,kind,token.raw_idx.is_some() as u32,0,0]);
        }
        for s in &file.styles {
            d.row(file,0,u32::MAX,&s.name,s.span,&s.attrs,&[]);
        }
        for c in file.components.iter().chain(&file.members) {
            let mut stack: Vec<_> = c.view.iter().rev().map(|n| (n,u32::MAX)).collect();
            while let Some((n,parent)) = stack.pop() {
                let row=match n {
                    Node::Element{tag,positional,attrs,span,..} => d.row(file,1,parent,tag,*span,attrs,positional),
                    _ => d.row(file,2,parent,"",Span::default(),&[],&[]),
                };
                for list in n.child_lists().collect::<Vec<_>>().into_iter().rev() {
                    stack.extend(list.iter().rev().map(|x| (x,row)));
                }
            }
        }
        d
    }
}
