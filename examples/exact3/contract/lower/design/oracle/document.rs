// Borrow only the File fields consumed by design lowering. Each row uses
// the syntax document format. Text ranges and edge lists share IDs.
use contract_syntax::{DesignSource, Expr, File, Span, ThemeDecl};

#[derive(Default)]
pub(super) struct Input {
    pub rows: Vec<u32>,
    pub cells: Vec<u64>,
    pub ranges: Vec<u32>,
    pub kinds: Vec<u8>,
    pub edges: Vec<u32>,
    pub text: Vec<u8>,
}
const NONE:u32=u32::MAX;
fn word(n:usize)->u32 {u32::try_from(n).unwrap()}

impl Input {
    fn row(&mut self,kind:u32,tag:u32,values:&[u32])->u32 {
        let id=word(self.rows.len()/4);
        let start=word(self.cells.len());
        self.cells.extend(values.iter().copied().map(u64::from));
        self.rows.extend([kind,tag,start,word(self.cells.len())]);
        id
    }
    fn string(&mut self,s:&str)->u32 {
        let id=word(self.kinds.len());
        self.kinds.push(0);
        self.ranges.push(word(self.text.len()));
        self.text.extend_from_slice(s.as_bytes());
        self.ranges.push(word(self.text.len()));
        id
    }
    fn list(&mut self,items:&[u32])->u32 {
        let id=word(self.kinds.len());
        self.kinds.push(1);
        self.ranges.push(word(self.edges.len()));
        self.edges.extend_from_slice(items);
        self.ranges.push(word(self.edges.len()));
        id
    }
    fn span(&mut self,s:Span)->u32 {
        self.row(2,0,&[s.line,s.col,s.end_col,s.source_id,0])
    }
    fn source(&mut self,s:&DesignSource)->u32 {
        let path=self.string(&s.path);
        let home=self.string(&s.home);
        let text=self.string(&s.text);
        let package=s.package.as_deref().map_or(NONE,|p|self.string(p));
        let root=s.root.as_deref().map_or(NONE,|p|self.string(p));
        self.row(109,0,&[path,home,text,s.source_id,s.bindable.into(),package,root])
    }
    fn theme(&mut self,t:&ThemeDecl)->u32 {
        let mut entries=Vec::new();
        for a in &t.entries {
            let name=self.string(&a.name);
            let site=self.span(a.span);
            let at=self.span(a.value.span());
            let value=match &a.value {
                Expr::Str(s,_)=>{let id=self.string(s);self.row(58,1,&[id,at])},
                Expr::Ident(s,_)=>{let id=self.string(s);self.row(58,7,&[id,at])},
                Expr::Bool(v,_)=>self.row(58,3,&[u32::from(*v),at]),
                // Parser entries are strings. An opaque nonstring has no
                // usable payload in this projection, but keeps its name.
                _=>self.row(58,4,&[at]),
            };
            entries.push(self.row(55,0,&[name,value,site,a.written.into()]));
        }
        let items=self.list(&entries);
        let span=self.span(t.span);
        self.row(108,0,&[items,span])
    }
    pub(super) fn project(file:Option<&File>,inline:Option<&ThemeDecl>)->Self {
        let mut d=Self::default();
        let empty=d.list(&[]);
        let expr=d.row(17,0,&[empty]);
        let names=d.row(16,0,&[empty,empty,empty,empty,expr,NONE,NONE]);
        let mut fields=[empty;29];
        fields[0]=names;
        fields[1]=NONE;
        fields[27]=NONE;
        fields[15]=inline.map_or(NONE,|t|d.theme(t));
        fields[16]=file.and_then(|f|f.design.as_ref()).map_or(NONE,|s|d.source(s));
        if let Some(f)=file {
            let packages:Vec<_>=f.package_designs.iter().map(|s|d.source(s)).collect();
            let libraries:Vec<_>=f.library_packages.iter().map(|s|d.string(s)).collect();
            fields[17]=d.list(&packages);
            fields[19]=d.list(&libraries);
        }
        d.row(20,0,&fields);
        d
    }
}
