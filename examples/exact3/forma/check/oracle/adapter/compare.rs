// Lossless typed projection. Discriminants, sizes, integers and text
// travel in shape order. The second loan carries all f64 fields in
// traversal order. Equality of either loan is decided by K.
#[derive(Default)]
struct Parts{shape:Vec<u8>,numbers:Vec<u8>}
impl Parts{
    fn tag(&mut self,t:u32){put(&mut self.shape,t)}
    fn real(&mut self,x:f64){self.numbers.extend(x.to_le_bytes())}
    fn word(&mut self,s:&str){text(&mut self.shape,s)}
    fn opt(&mut self,s:&Option<String>){
        self.tag(s.is_some() as u32);if let Some(w)=s{self.word(w)}
    }
    fn residual(&mut self,r:&crate::residual::Residual){
        use crate::residual::Atom::*;
        self.real(r.px);self.tag(r.terms.len() as u32);
        for (a,v) in &r.terms{
            self.real(*v);
            match a{
                Base(s)=>{self.tag(0);self.word(s)},
                Min(q)|Max(q)=>{
                    self.tag(if matches!(a,Min(_)){1}else{2});self.tag(q.len() as u32);
                    for child in q{self.residual(child)}
                }
                Clamp(q)=>{self.tag(3);for child in q.iter(){self.residual(child)}}
            }
        }
    }
    fn length(&mut self,v:&Length){
        match v{
            Length::Px(x)=>{self.tag(0);self.real(*x)},
            Length::Rem(x)=>{self.tag(1);self.real(*x)},
            Length::Em(x)=>{self.tag(2);self.real(*x)},
            Length::Named(s)=>{self.tag(3);self.word(s)},
            Length::Base(r)=>{self.tag(4);self.residual(r)},
        }
    }
    fn half(&mut self,h:&Half){
        let w=match h{
            Half::Legacy(c,w)=>{self.tag(1);self.shape.extend([c.r,c.g,c.b]);self.real(c.a);w}
            Half::Wide(w)=>{self.tag(2);w}
        };
        self.tag(w.space as u32);self.shape.extend(w.missing.map(u8::from));
        for n in w.c{self.real(n)}self.real(w.alpha)
    }
    fn color(&mut self,f:&Folded){
        match f{
            Folded::One(a)=>{self.tag(1);self.half(a)}
            Folded::Pair(a,b)=>{self.tag(2);self.half(a);self.half(b)}
            Folded::Host(_)=>self.shape.extend(fold::pack_check(f))
        }
    }
    fn loan(v:&Option<Value>)->Self{
        use crate::shadow::ShadowLength;
        let mut p=Self::default();
        match v{
            None=>{}
            Some(Value::Color(f))=>{p.tag(0);p.color(f)}
            Some(Value::Length(l))=>{p.tag(1);p.length(l)}
            Some(Value::Number(n))=>{p.tag(2);p.real(*n)}
            Some(Value::Shadow(s))=>{
                p.tag(3);p.tag(s.text as u32);p.tag(s.list.len() as u32);
                for layer in &s.list{
                    p.tag(layer.inset as u32);p.tag(layer.lengths.len() as u32);
                    for l in &layer.lengths{
                        match l{
                            ShadowLength::Px(n)=>{p.tag(0);p.real(*n)}
                            ShadowLength::Base(r)=>{p.tag(1);p.residual(r)}
                        }
                    }
                    p.tag(layer.color.is_some() as u32);
                    if let Some(c)=&layer.color{p.color(c)}
                }
            }
            Some(Value::Duration(n))=>{p.tag(5);p.real(*n)}
            Some(Value::Easing(s))=>{p.tag(6);p.word(s)}
            Some(Value::Type(t))=>{
                p.tag(7);p.opt(&t.style);p.tag(t.weight.is_some() as u32);
                if let Some(w)=t.weight{p.tag(w as u32)}
                p.length(&t.size);p.opt(&t.leading);p.opt(&t.family)
            }
            Some(Value::Family(s))=>{p.tag(8);p.word(s)}
            Some(Value::Inherited(k))=>{p.tag(9);p.tag(*k as u32)}
        }
        p
    }
}

impl Loans<'_>{
    fn sweep(&mut self){
        loop{
            let n=k::forma_reverse(&mut self.g).unwrap() as usize;
            if n<=self.g.len(){break}
            self.g.resize(n,0);
        }
        #[cfg(test)]
        let every=influence_tests::every_token(&[vec![]],1)[0].len() as u32;
        #[cfg(not(test))]
        let every=0;
        let stock=self.dials.clone();
        let reserved=self.values.len();
        let mut arg=[0;4];let mut answer=0;
        let mut scratch=[0;64];
        let mut prior=std::mem::take(&mut self.err);
        loop{
            let action=k::forma_sweep(self.tab,every,answer,&mut self.g,&mut arg).unwrap();
            let d=arg[0] as usize;
            match action{
                0=>break,
                1=>{
                    let color=match &stock[d]{Some(DialValue::Color(f))=>fold::pack_check(f),_=>vec![]};
                    answer=k::forma_trial(self.tab,&color,arg[0],arg[1],&mut scratch).unwrap();
                    if answer>1{
                        let mut r=View(&scratch[..answer as usize]);let tag=r.word();
                        self.dials[d]=if tag==0{Some(DialValue::Color(fold::unpack_check(r.0)))}
                        else{read_dial(tag+1,f64::from_le_bytes(r.0.try_into().unwrap()),None)}
                    }
                }
                2=>{
                    let h=self.value(arg[1],arg[2]);
                    let base=Parts::loan(&self.values[arg[3] as usize]);
                    let other=Parts::loan(&self.values[h as usize]);
                    while k::forma_observe(&base.shape,&other.shape,&base.numbers,&other.numbers,arg[0],arg[1],&mut self.g).unwrap()==u32::MAX{grow(&mut self.g)}
                }
                3=>{self.dials[d]=stock[d].clone();self.values.truncate(reserved)}
                _=>unreachable!()
            }
        }
        std::mem::swap(&mut self.err,&mut prior);
        report(&mut self.err,|b|k::forma_completeness(self.s,self.tab,&self.g,b).unwrap() as u64);
    }
}
