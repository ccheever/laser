use crate::vnext::{Payloads,PureAssertScope};
use crate::CompileError;
use contract_syntax::RouteParamKindAst;
use contract_types::Checked;

use std::collections::BTreeMap;

struct PageLoans {
    control: Vec<u32>,
    paths: Vec<u32>,
    url: Vec<u8>,
}

impl PageLoans {
    fn send(&mut self, op:u32, tag:u32, sizes:[usize;3], inputs:[&str;4], variants:&[u8]) -> u32 {
        let [a,b,c]=sizes.map(|x|u32::try_from(x).unwrap());
        let [name,candidate,pattern,raw]=inputs.map(str::as_bytes);
        loop {
            let code=cli_k::cli_pages_step(op,tag,a,b,c,name,candidate,pattern,raw,variants,
                &mut self.control,&mut self.paths,&mut self.url).unwrap();
            if code!=250 {return code}
            if op==1 {self.control.resize(sizes[0]+16,0);}
            else {
                self.paths.resize(crate::vnext::grow_loan(self.paths.len(),0),0);
                self.url.resize(crate::vnext::grow_loan(self.url.len(),0),0);
            }
        }
    }
}

// These views are valid only until the next VM result is stored.
fn index_list(value:&[u8], ranges:&mut Vec<u64>)->Option<usize> {
    loop {
        match cli_k::cli_page_list(value,ranges).unwrap() {
            -2=>return None,
            -1=>ranges.resize(crate::vnext::grow_loan(ranges.len(),0),0),
            n=>return Some(usize::try_from(n).unwrap()),
        }
    }
}

fn slug(value:&[u8], span:u64)->Option<&str> {
    if span==0 {return None}
    let start=(span>>32) as usize;
    Some(std::str::from_utf8(&value[start..start+span as u32 as usize]).unwrap())
}

pub(crate) fn eval_route_pages(checked:&Checked<'_>) -> Result<Option<BTreeMap<String,Vec<String>>>,Vec<CompileError>> {
    let mut mem=PageLoans{control:vec![0;16],paths:vec![0;512],url:vec![0;128]};
    let mut errors=Vec::new();
    let mut op=mem.send(0,0,[0;3],["";4],&[]);
    assert_eq!(op,1);
    let file=checked.file;
    let mut names=Vec::new();
    let mut fields=Vec::new();
    let mut loans=Vec::new();
    if let Some(routes)=&file.routes {
        for (i,row) in routes.rows.iter().enumerate() {
            for field in &row.fields {
                let external=contract_types::routes::is_external_pages_call(&field.value,&checked.types.shapes);
                fields.extend([u32::try_from(i).unwrap(),names.len().try_into().unwrap(),
                               field.name.len().try_into().unwrap(),u32::from(external)]);
                names.extend_from_slice(field.name.as_bytes());
                loans.push((row,field));
            }
        }
    }
    let mut selected=vec![0;loans.len()];
    let count=cli_k::cl_compile_route_pages_plan(&names,&fields,&mut selected).unwrap();
    assert_ne!(count,u32::MAX);
    if count==0 {
        assert_eq!(mem.send(op,0,[0;3],["";4],&[]),102);
        return Ok(None);
    }
    selected.truncate(count as usize);
    let source=|i:usize| loans[selected[i] as usize];
    let routes=file.routes.as_ref().unwrap();
    let (plan,items)=match contract_lower::compile_route_pages_plan(checked) {
        Ok(Some(pair))=>pair,
        Ok(None)=>panic!("missing compiled page expressions"),
        Err(es)=>{
            errors.extend(es.into_iter().map(CompileError::from));
            assert_eq!(mem.send(op,2,[0;3],["";4],&[]),101);
            return Err(errors);
        }
    };
    assert_eq!(items.len(),selected.len());
    op=mem.send(op,1,[routes.rows.len(),routes.redirects.len(),items.len()],["";4],&[]);
    let mut table=None;
    let mut leases=Payloads::new(items.len());
    let mut ranges=vec![0;16];
    let mut detail=String::new();
    let mut enum_name="";
    let mut variants=Vec::new();
    let mut msg=vec![0;256];
    let mut headers=Vec::new();
    let mut messages:Vec<String>=Vec::new();
    loop {
        let item=mem.control[4] as usize;
        let row=mem.control[5] as usize;
        let index=mem.control[7] as usize;
        let mut args=["";4];
        let mut sizes=[0;3];
        let mut tag=0;
        match op {
            2=>{
                let r=&routes.rows[row];
                tag=u32::from(r.notfound);
                args[2]=&r.pattern;
            }
            3=>args[2]=&routes.redirects[mem.control[15] as usize].from_pattern,
            4=>{
                variants.clear();
                detail.clear();
                enum_name="";
                match exact_core_eval::lower(plan.code(items[item].code)) {
                    Err(e)=>{tag=1;detail=e.to_string();}
                    Ok(steps)=>match exact_core_eval::run(&steps,&plan,&mut PureAssertScope::new(&plan)) {
                        Err(e)=>{tag=2;detail=format!("{e:?}");}
                        Ok(v)=>{
                            leases.put(mem.control[4],&v);
                            match index_list(leases.wire(mem.control[4]).unwrap(),&mut ranges) {
                                Some(n)=>sizes[0]=n, None=>tag=3,
                            }
                        }
                    }
                }
            }
            5=>{
                let r=&routes.rows[row];
                args[0]=&source(item).0.name;
                args[1]=&r.name;
                sizes[0]=file.enums.len();
                use RouteParamKindAst::*;
                tag=match r.path_params.first().map(|p|&p.kind) {
                    None|Some(Text)=>0,Some(SafeUint)=>1,Some(SafeInt)=>2,Some(Bool)=>3,
                    Some(Enum(name))=>{enum_name=name;4}
                };
            }
            6=>{
                let decl=&file.enums[mem.control[11] as usize];
                args[0]=enum_name;
                args[1]=&decl.name;
            }
            7=>{
                let value=leases.wire(mem.control[4]).unwrap();
                if index==0 && mem.control[13]==4 && mem.control[11]<mem.control[12] {
                    for v in &file.enums[mem.control[11] as usize].variants {
                        variants.extend_from_slice(v.name.as_bytes());
                        variants.push(0);
                    }
                }
                args[2]=&source(item).0.pattern;
                if let Some(raw)=slug(value,ranges[index]) {args[3]=raw;} else {tag=1;}
            }
            8=>{
                let key=mem.control[14] as usize;
                let id=cli_k::cli_page_lease(&mem.control).unwrap();
                let value=leases.wire(id).unwrap();
                let n=index_list(value,&mut ranges).unwrap();
                let values=ranges[..n].iter().map(|&span|slug(value,span).unwrap().to_owned()).collect();
                let table=table.get_or_insert_with(||contract_types::routes::table(routes));
                table.routes[key].allowed_values=Some(values);
            }
            9=>{
                let table=table.get_or_insert_with(||contract_types::routes::table(routes));
                if let Err(e)=contract_types::routes::check_table(routes,&table) {
                    errors.push(CompileError::from(e));
                    tag=1;
                }
            }
            10=>{
                let raw=if mem.control[9]<20 {
                    slug(leases.wire(mem.control[4]).unwrap(),ranges[index]).unwrap_or("")
                } else {""};
                let other=routes.rows.get(mem.paths[3] as usize).map_or("",|r|r.name.as_str());
                let url=&mem.url[..mem.paths[4] as usize];
                let len=loop {
                    let n=cli_k::cli_pages_diagnostic(mem.control[9],mem.control[7],mem.control[6],
                        source(item).0.name.as_bytes(),raw.as_bytes(),url,other.as_bytes(),
                        enum_name.as_bytes(),&variants,detail.as_bytes(),&mut msg).unwrap();
                    if n!=-1 {break usize::try_from(n).unwrap()}
                    msg.resize(crate::vnext::grow_loan(msg.len(),0),0);
                };
                // Keep the exact K-produced ID and text on the same lease.
                let id=messages.len() as u32;
                headers.resize(headers.len()+6,0);
                assert!(cli_k::cli_report(2,id,mem.control[4],id,id+1,&mut headers).unwrap());
                messages.push(String::from_utf8(msg[..len].to_vec()).unwrap());
            }
            100=>return Ok(Some(table.unwrap().routes.into_iter()
                .filter_map(|row|row.allowed_values.map(|values|(row.name,values))).collect())),
            101=>{
                for row in headers.chunks_exact(6) {
                    let mut fields=messages[row[1] as usize].splitn(3,'\0');
                    let pass=match (row[0],fields.next()) {(2,Some("routes"))=>"routes",_=>unreachable!()};
                    let id=fields.next().unwrap().into();
                    let message=messages[row[2] as usize].splitn(3,'\0').nth(2).unwrap().into();
                    errors.push(CompileError{pass,id,message,span:source(row[3] as usize).1.span,
                        file:None,related:Box::new([])});
                }
                return Err(errors)
            }
            _=>panic!("page request {op}"),
        }
        op=mem.send(op,tag,sizes,args,&variants);
    }
}
