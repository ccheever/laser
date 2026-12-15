use exact_data_seam::{DataSource,DataError,Value};
use exact_engine_api::{Reply,CallFailureKind};
use exact_engine_carrier::Adapter;

struct Probe;
impl DataSource for Probe {
    fn query(&mut self, name:&str, args:&[Value])->Result<Value,DataError>{
        match name {
            "echo"=>Ok(Value::list(args.to_vec())),
            "error"=>Err(DataError::Unavailable("no line today".into())),
            "panic"=>panic!("the probe panics"),
            "bad"=>Err(DataError::BadArguments("bad".into())),
            _=>Err(DataError::UnknownSource(name.into()))
        }
    }
}
fn main(){
    for (i,(name,result)) in [("echo",1),("error",4),("panic",5),("bad",3),("other",2),("echo",0)].into_iter().enumerate(){
        let args=if result==0 {vec![]} else {Value::list(vec![Value::Number(3.)]).to_bytes()};
        let code=match Adapter(Probe).answer(name,&args){
            Reply::Called(Ok(_))=>0,
            Reply::Called(Err(e))=>match e.kind {CallFailureKind::UnknownSource=>1,CallFailureKind::BadArguments=>2,CallFailureKind::Unavailable=>3},
            _=>unreachable!()
        };
        println!("pub fn test_ec_answer_{i}() -> bool:\n\treturn ec_answer(list: {}, completion: {result})=={code}", result!=0);
    }
}
