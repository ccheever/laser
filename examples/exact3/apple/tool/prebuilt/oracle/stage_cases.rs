mod k {include!("abi/generated_stages.rs");}
mod reference {include!("warm.rs");}
use sha2::{Digest,Sha256};
fn main(){
    let words=["install","launch","first scene","compile","INstall","compile ","","launch\n","☂"];
    let mut state=17u64;
    let mut n=0;
    for i in 0..std::env::args().nth(1).unwrap().parse::<usize>().unwrap(){
        state^=state<<13;state^=state>>7;state^=state<<17;
        let mut names=Vec::new();
        let mut v=state;
        for _ in 0..i%15 {names.push(words[(v%9)as usize]);v/=9;}
        let stages=names.iter().map(|s|serde_json::json!({"name":s})).collect::<Vec<_>>();
        let want=reference::warm_failures(&stages);
        let flag=k::at_prebuilt_warm(names.join("\0").as_bytes()).unwrap();
        let got=["warm open compiles","missing install","missing launch","missing first scene"].into_iter()
            .enumerate().filter_map(|(j,s)|if flag&(1<<j)!=0{Some(s.to_owned())}else{None}).collect::<Vec<_>>();
        assert_eq!(got,want,"{i} {names:?}");
        let bytes=&state.to_le_bytes().repeat(20)[..i%151];
        let expected=format!("{:x}",Sha256::digest(bytes));
        let mut hex=[0;64];
        assert!(k::at_prebuilt_digest(bytes,&mut hex).unwrap());
        assert_eq!(hex,expected.as_bytes(),"{i} {bytes:?}");
        let mut key=expected.into_bytes();
        if i%2==0 {key[i%64]^=1}
        assert_eq!(k::at_prebuilt_validate(&key,bytes).unwrap(),i%2!=0,"{i} {key:?}");
        n+=1;
    }
    println!("{n}");
}
