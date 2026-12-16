include!(env!("ANDROID_BINDINGS"));
struct Commit {node:u64}
impl Commit {
    fn wire_id(&self)->u32{9+(self.node%9) as u32}
    fn format_payload(&self)->String{"é,123".into()}
}
#[derive(Default,Debug,PartialEq)]
struct Env { fault:usize, calls:usize, log:Vec<(usize,String)> }
impl Env {
    fn record(&mut self,op:usize,text:String)->Result<(),usize>{
        self.calls+=1;
        self.log.push((op,text));
        if self.calls==self.fault {Err(self.calls)}else{Ok(())}
    }
    fn new_string(&mut self,text:String)->Result<usize,usize>{
        self.record(0,text)?;
        Ok(self.calls)
    }
    fn delete_local_ref(&mut self,id:usize){self.log.push((id+100,String::new()));}
}
struct Array;
impl Array {
    fn set_element(&self,env:&mut Env,index:usize,id:&usize)->Result<(),usize>{
        env.record(index+1,id.to_string())
    }
}
include!(env!("ANDROID_COMMIT_TEST"));
fn main(){
    let mut count=0;
    for i in 0..std::env::args().nth(1).unwrap().parse::<usize>().unwrap(){
        let node=(i as u64).wrapping_mul(0xc56b712a6873214d);
        let mut a=Env{fault:i%13,..Env::default()};
        let mut b=Env{fault:i%13,..Env::default()};
        let commits=||[Commit{node},Commit{node:!node}];
        assert_eq!(stock(&mut a,Array,commits()),adapted(&mut b,Array,commits()),"result {i}");
        assert_eq!(a,b,"trace {i} node {node}");
        count+=1;
    }
    println!("{count}");
}
