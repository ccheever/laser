// Serialization only. Every child is a prior record in this invocation.
#[derive(Default)]
struct Terms<'a> {
    words: Vec<u32>,
    text: Vec<u8>,
    original: Vec<&'a Term>,
    fields: Vec<&'a str>,
}
impl<'a> Terms<'a> {
    fn text(&mut self, s:&str)->(u32,u32) {
        let offset=self.text.len() as u32;
        self.text.extend(s.as_bytes());
        (offset,s.len() as u32)
    }
    fn add(&mut self,t:&'a Term,row:[u32;4])->u32 {
        let id=self.original.len() as u32;
        self.words.extend(row);
        self.original.push(t);
        id
    }
    // Payloads remain in the host value table. Copy their structure, never
    // their debug spelling, so K can compare nested values including numbers.
    fn literal(&mut self,t:&'a Term,v:&Value)->u32 {
        let row=match v {
            Value::Bool(b)=>[1+*b as u32,0,0,0],
            Value::Number(n)=>[4,n.to_bits() as u32,(n.to_bits()>>32) as u32,0],
            Value::Unit=>[15,0,0,0],
            Value::Option(None)=>[16,0,0,0],
            Value::Option(Some(x))=>[17,self.literal(t,x),0,0],
            Value::List(items)|Value::Record(items)=>{
                let mut tail=self.add(t,[18,0,0,0]);
                for child in items.iter().rev() {
                    let i=self.literal(t,child);
                    tail=self.add(t,[19,i,tail,0]);
                }
                [if matches!(v,Value::List(_)){20}else{21},tail,0,0]
            }
            Value::InlineStr(_)|Value::HeapStr(_)=>{
                let (a,b)=self.text(v.as_str().unwrap());
                [3,a,b,0]
            }
        };
        self.add(t,row)
    }
    fn encode(&mut self,t:&'a Term)->u32 {
        let row=match t {
            Term::Literal(v)=>return self.literal(t,v),
            Term::RouteName=>[5,0,0,0],
            Term::Param(i)=>[6,*i as u32,0,0],
            Term::Query(s)=>{let (a,b)=self.text(s);[7,a,b,0]}
            Term::Eq(a,b)=>[8,self.encode(a),self.encode(b),0],
            Term::Not(a)=>[9,self.encode(a),0,0],
            Term::If(a,b,c)=>[10,self.encode(a),self.encode(b),self.encode(c)],
            Term::Record(fields)=>{
                let mut tail=self.add(t,[11,0,0,0]);
                for (key,value) in fields.iter().rev() {
                    let i=self.encode(value);
                    let id=self.fields.iter().position(|x|*x==key).unwrap_or_else(||{self.fields.push(key); self.fields.len()-1});
                    tail=self.add(t,[12,i,tail,id as u32]);
                }
                return tail
            }
            Term::OptSome(a)=>[13,self.encode(a),0,0]
        };
        self.add(t,row)
    }
    fn eval(&self,name:&str,own:Option<&[u16]>,held:&[u32])->(Vec<u32>,Option<Value>){
        let mut tags=vec![0;self.original.len()];
        let positions:Vec<_>=own.unwrap_or_default().iter().map(|k|*k as u32).collect();
        let n=k::web_routing_decide(&self.words,&self.text,name.as_bytes(),own.is_some() as u8,&positions,held,&mut tags).unwrap();
        let value=match n {
            0=>None,1=>Some(Value::Bool(false)),2=>Some(Value::Bool(true)),
            3=>Some(Value::str("")),4=>Some(Value::str(name)),
            5.. =>match self.original[(n-5) as usize] {Term::Literal(v)=>Some(v.clone()),_=>unreachable!()},
            _=>panic!("rejected launch term {n}")
        };
        (tags,value)
    }
    fn decode(&self,tags:&[u32],index:u32)->Term {
        let i=index as usize;
        let row=&self.words[i*4..];
        let child=|j:usize| Box::new(self.decode(tags,row[j]));
        match tags[i] {
            1=>Term::Literal(Value::Bool(false)),
            3 if row[0]!=3=>Term::Literal(Value::str("")),
            8=>Term::Eq(child(1),child(2)),
            9=>Term::Not(child(1)),
            10=>Term::If(child(1),child(2),child(3)),
            _=>self.original[i].clone()
        }
    }
}

fn decide(gate:&Term, own:Option<&[u16]>,name:&str)->(Term,Option<Value>) {
    let mut packet=Terms::default();
    let root=packet.encode(gate);
    let (tags,value)=packet.eval(name,own,&[]);
    (packet.decode(&tags,root),value)
}

#[cfg(test)]
fn at<'t>(t:&'t Term,name:&str,held:&mut Vec<(&'t Term,bool)>)->Option<Value>{
    let mut packet=Terms::default();
    let mut pairs=vec![];
    for (term,b) in held { pairs.extend([packet.encode(term),1+*b as u32]); }
    packet.encode(t);
    packet.eval(name,None,&pairs).1
}
#[cfg(test)]
fn on_route(t:&Term,own:&[u16])->Term {decide(t,Some(own),"").0}

fn js(t:&Term)->String {js_for_kind(t,TypeKind::String)}
fn js_for_kind(t:&Term,kind:TypeKind)->String {
    let kind=match kind { TypeKind::Number=>1,TypeKind::Bool=>2,_=>0 };
    let mut packet=Terms::default();
    packet.encode(t);
    k::write("js",512,|dst|k::web_routing_js(&packet.words,&packet.text,kind,dst)).unwrap()
}
