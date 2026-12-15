from pathlib import Path
def controls(src,adapter,helpers):
 def replace(start,stop,body):
  nonlocal src
  a=src.index(start)
  b=src.index(stop,a)
  src=src[:a]+body+'\n'+src[b:]
 replace('let point_seed =','let mut images =','let point_seed=kcuts::sf_seed(seed,point.as_bytes()).unwrap();')
 replace('let seed = branch','let states =','let seed=kcuts::sf_seed(point_seed,branch.as_bytes()).unwrap();')
 replace('let mut fields = line','drive::<S>', '''
 let mut fields=[0;6];
 let mut parsed=[0];
 if !kcuts::sf_replay(line.as_bytes(),&mut fields,&mut parsed).unwrap(){return None}
 let seed=parsed[0];
 let [a,b,c,d,e,f]=fields.map(|x|x as usize);
 let (site,outer,inner)=(&line[a..b],&line[c..d],&line[e..f]);''')
 replace('fn include(&mut self','fn check<S:',(adapter/'prefix.rs').read_text())
 replace('let rows = match S::open','let end = self','''
 let opened=S::open(files.clone(),epoch);
 let status=match &opened{Ok(_)=>0,Err(OpenError::CannotRecover)=>1,_=>2};
 let rows=match kcuts::sf_accept(must_refuse,status,files.edits() as u64).unwrap(){
  6=>return Ok(()),0=>opened.unwrap().entries(),_=>return Err(fail(Rule::Refusal))
 };''')
 replace('let floor = self','let (key, place)', 'self.select(&rows,end,false).map_err(fail)?;')
 replace('let floor = *oracle','oracle.prefixes.truncate','let selected=oracle.select(&rows,oracle.prefixes.len(),true).map_err(|rule|finding(seed,&after,"-",rule,report))?;')
 replace('if !refused || files.take_trace','return Err((Rule::Refusal','if !kcuts::sf_refused(refused,files.take_trace(false).last().map_or(u64::MAX,|p|p.0 as u64),call as u64).unwrap(){')
 src=src.replace('actual == committed || (point != "commit/ack" && actual == rows)','kcuts::sf_valid(true,actual==rows,actual==committed,point=="commit/ack").unwrap()')
 replace('if writer.commit(*durability, edits).is_ok()', 'return Err(finding(seed, &after, "-", Rule::Refusal, report));','if kcuts::sf_after(0,true,writer.commit(*durability,edits).is_ok(),false,writer.entries()!=rows,files.edits()!=before).unwrap()!=0 {')
 replace('if writer.commit(*durability, edits).is_ok()', 'return Err(finding(seed, &after, "-", Rule::Refusal, report));','if kcuts::sf_after(1,false,writer.commit(*durability,edits).is_ok(),files.refusal_pending(),writer.entries()!=before,false).unwrap()!=0 {')
 src=src.replace('if first.commit(*durability, edits).is_ok() || before != files.edits() {','if kcuts::sf_after(3,false,first.commit(*durability,edits).is_ok(),false,false,before!=files.edits()).unwrap()!=0 {')
 replace('line: format!("seed=', '        rule,','''line:{
 let mut dst=vec![0;point.len()+choices.len()+96];
 let n=kcuts::sf_finding(seed,point.as_bytes(),choices.as_bytes(),rule as u32,&mut dst).unwrap();
 String::from_utf8(dst[..n as usize].to_vec()).unwrap()
 },''')
 return src+'\n'+helpers
