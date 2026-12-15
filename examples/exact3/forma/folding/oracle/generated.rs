use exact_forma::*;
fn at(line:u32,x:&str)->At<String>{At{line,col:line+2,value:x.to_owned()}}
fn main(){
 let v=Vocab{bases:vec!["space.md".into(),"space.sm".into()],named_lengths:vec!["hairline".into()],roles:vec![Role{name:"Canvas".into(),system:true,accent:false,fallback:["#fff".into(),"#000".into()]},Role{name:"fg".into(),system:false,accent:false,fallback:["#fff".into(),"#000".into()]}],..Vocab::default()};
 let mut state=4691u64;
 let mut next=|n:usize|{state^=state<<13;state^=state>>7;state^=state<<17;state as usize%n};
 for id in 0..2400{
  let mut d=Design::default();
  d.name=format!("test{id}");
  d.axes=vec![Axis{name:at(1,"m"),values:vec!["a".into(),"b".into(),"c".into()],under_dark:id%5==0}];
  if id%7!=0{
    let (kind,value,range)=match id%6{
     0=>(DialKind::Color,"#123456",None),
     1=>(DialKind::Length,"3px",Some(("0".into(),"9px".into()))),
     2=>(DialKind::Number,"0.2",Some(("-1".into(),"2".into()))),
     3=>(DialKind::Number,"inherit",None),
     4=>(DialKind::Length,"inherit",None),
     _=>(DialKind::Color,"inherit",None)
    };
    d.dials.push(Dial{name:at(2,"dial"),kind,value:at(2,value),range,meta:vec![]});
  }
  let choices=["#123","black","light-dark(#123,#fff)","dial","3px","space.md","space.sm","hairline","calc(2 * space.md)","calc(dial + 3px)","calc(dial / 0)","Canvas","-exact-fg","inherit","bad(","5","1s","linear","t1","t4","calc(t0 * 2)","0 1px black","\"Inter\", serif","max(0,3px)"];
  let count=2+next(8);
  for j in 0..count{
   let key=match (id%19,j){(0,1)=>"Canvas".into(),(1,1)=>"fg".into(),(2,1)=>"space.md".into(),(3,1)=>"hairline".into(),_=>format!("t{j}")};
   let value=if j==0 && !d.dials.is_empty(){"dial".to_owned()}else if id%3==0 && j!=0{format!("t{}",next(j))}else{choices[next(choices.len())].to_owned()};
   let mut t=Token{name:at(j as u32+3,&key),value:at(j as u32+3,&value),kind:None,meta:vec![],whens:vec![]};
   if id%4!=0 && next(4)==0{t.kind=Some(["length","color","number","family","box-shadow","unknown"][next(6)].to_owned())}
   if id%3!=0 && next(3)==0{
    for i in 0..=next(3){t.whens.push(When{line:45+i as u32,col:5,conds:vec![("m".into(),["a","b","c"][next(3)].into())],value:at(45+i as u32,choices[next(choices.len())])})}
   }
   if id%11==0 && j==1{t.meta.push(("pair".into(),"t0,Canvas".into()))}
   d.tokens.push(t);
  }
  let res=traced(||check_design_cached(d.clone(),&v));
  assert_eq!(res,traced(||check_design_cached(d.clone(),&v)));
  let ir=res.as_ref().ok().map(|f|f.ir());
  println!("{id} {res:?} {ir:?}");
 }
}
