use contract::{Widget,snapshot::{check_refreshes,compile,Declaration,Entry}};
use exact_data_seam::{Answer,DataError,DataSource,Request,Store};
use exact_plan::Value;
use serde_json::json;
include!("widget.rs");
struct Data(Result<Answer,DataError>,Vec<u64>);
impl DataSource for Data {
    fn query(&mut self,_:&str,_:&[Value])->Result<Value,DataError>{unreachable!()}
    fn answer(&mut self,_:&mut Store,n:&str,args:&[Value])->Result<Answer,DataError>{
        assert_eq!(n,"refreshCard");
        assert_eq!(args,&[Value::Number(0.0)]);
        self.0.clone()
    }
    fn discard(&mut self,token:u64){self.1.push(token);}
}
fn main(){
    let plan=compile(&source("    text title","",""),&widget()).unwrap();
    let entries=std::collections::BTreeMap::from([("next-trains".into(),Entry{
        declaration:Declaration::Widget(widget()),admission:None,plan
    })]);
    let cases=[
        (0,false,Ok(Answer::Now(Value::str("oops")))),
        (0,false,Ok(Answer::Now(Value::list(vec![])))),
        (0,false,Ok(Answer::Now(Value::list(vec![Value::record(vec![Value::Number(0.)])])))),
        (1,true,Ok(Answer::Later(Request::continuation(7)))),
        (1,false,Ok(Answer::Later(Request::get("x")))),
        (2,false,Err(DataError::UnknownSource("x".into()))),
        (3,false,Err(DataError::BadArguments("argument 0 is not a number".into()))),
        (4,false,Err(DataError::Unavailable("seeded away".into()))),
        (5,false,Err(DataError::DeferredAtBake{message:"later".into(),warning:true})),
        (6,false,Err(DataError::Interface("boundary ✗".into()))),
        (7,false,Err(DataError::Failed(exact_data_seam::failure::FailureCode::Offline,"no session".into(),String::new()))),
        (8,false,Err(DataError::Overrun("late".into()))),
    ];
    for (tag,pending,result) in cases {
        let mut data=Data(result,vec![]);
        let msg=check_refreshes(&entries,&mut data).err().unwrap_or_else(|| "-".to_owned());
        let discarded=data.1==[7];
        assert!(discarded||data.1.is_empty());
        println!("{tag}\t{pending}\t{discarded}\t{msg}");
    }
}
