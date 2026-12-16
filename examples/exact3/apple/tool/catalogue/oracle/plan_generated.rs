//! Generate Cargo output lines and compare the entire observation stream.
#[path="abi/apple_join.rs"]
mod k;
include!("audit_functions.rs");

struct Random(u64);
impl Random {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize
    }
    fn pick<'a,T>(&mut self, choices:&'a [T])->&'a T {
        &choices[self.next()%choices.len()]
    }
    fn text(&mut self)->String {
        let mut s=String::new();
        for _ in 0..self.next()%7 {
            s.push_str(self.pick(&["x","a","💡","/","//",".","..","-","\\","\""," ","\u{0}","\u{1}",
                                  "/deps/","lib","a.b","/out/","./","-ab","/build-script-build","x.a","\n"]));
        }
        s
    }
    fn output(&mut self,i:usize)->String {
        use serde_json::json;
        let mut lines=Vec::new();
        let id=self.text();
        let path=self.text();
        let src=self.pick(&["/w/src","/w/p/src","/x","src",""]).to_string();
        let mut a=json!({"reason":"compiler-artifact","package_id":id,"manifest_path":"/w/p/Cargo.toml",
            "target":{"src_path":src},"filenames":["out/libx.a"]});
        let mut b=json!({"reason":"build-script-executed","package_id":id,"out_dir":"build/a/out"});
        match self.next()%17 {
            0=>a["target"]=json!({"name":"x"}),
            1=>a["manifest_path"]=json!(path),
            2=>a["filenames"]=json!([path,null]),
            3=>a["filenames"]=json!([path,"deps/x.a","deps//x.a"]),
            4=>a["target"]["src_path"]=json!(path),
            5=>b["out_dir"]=json!(path),
            6=>b["package_id"]=json!(path),
            7=>a["filenames"]=json!([]),
            8=>a["target"]=json!([{"src_path":"x"}]),
            9=>a["reason"]=json!(path),
            10=>a["package_id"]=json!({"not":"text"}),
            11=>b["out_dir"]=json!({"nested":null}),
            12=>a["filenames"]=json!([null]),
            13=>a["filenames"]=json!(path),
            _=>{}
        }
        for _ in 0..1+self.next()%5 {
            let mut line=match self.next()%11 {
                0..=4=>a.to_string(),
                5..=7=>b.to_string(),
                8=>json!([a,b]).to_string(),
                9=>format!("{{\"reason\":0,\"x\":{i},{}", &a.to_string()[1..]),
                _=>self.text()
            };
            if self.next()%11==0 && !line.is_empty() {
                let at=self.next()%line.len();
                if line.is_char_boundary(at) {line.insert(at,*self.pick(&[',',':','"',']','}','\r','\u{0}','x','1','\\']));}
            }
            lines.push(line);
        }
        lines.join(self.pick(&["\n","\r\n","\n\n"]))
    }
}

thread_local! {
    static EVENTS:std::cell::RefCell<Vec<(u32,Vec<u8>,Vec<u8>)>>=Default::default();
    static CONTENT:std::cell::RefCell<(String,String,bool)>=Default::default();
}
fn trace(code:u32,p:&Path,s:&str) {
    EVENTS.with(|v|v.borrow_mut().push((code,p.as_os_str().as_encoded_bytes().to_vec(),s.as_bytes().to_vec())));
}
fn trace_file(p:&Path)->bool {
    let yes=CONTENT.with(|v|v.borrow().2);
    trace(2,p,if yes {"x"} else {""});
    yes
}

fn compare(output:&str) {
    let result=audit::check_compiler_inputs(output,Path::new("/w"),Path::new("/b"),|_|true);
    let mut data=Vec::new();
    let mut cuts=vec![0u32];
    let mut records=0;
    let mut paths=Vec::new();
    let mut ends=Vec::new();
    let mut events=EVENTS.with(|v|std::mem::take(&mut *v.borrow_mut()));
    events.retain(|(code,p,_)|{
        if *code!=0 {return true;}
        paths.extend_from_slice(p);
        ends.push(paths.len() as u32);
        false
    });
    match result {
        Ok(())=>events.push((0,paths,vec![])),
        Err(e)=>events.push((3,e.to_string().into_bytes(),vec![]))
    }
    let mut tape=vec![0;output.len().max(512)];
    let mut canonical=vec![0;output.len()+512];
    let mut dst=[0;4096];
    let mut reply=[0;128];
    for (code,bytes,answer) in events {
        let got=k::at_audit_plan(output.as_bytes(),b"/w",&data,&cuts,&mut tape,&mut canonical,
           &mut [0;512],&mut [0;512],&mut [0;512],&mut [0;512],&mut [0;512],&mut [0;512],
           &mut [0;512],&mut reply,&mut dst).unwrap();
        assert_eq!((got,&dst[..reply[0] as usize]),(code,bytes.as_slice()));
        if got==0 {
            assert_eq!(reply[1],records);
            assert_eq!(&reply[3..3+reply[2] as usize],ends);
        }
        if got==1 {records+=1;}
        data.extend_from_slice(&answer);
        cuts.push(data.len() as u32);
    }
}

fn compare_fresh(rng:&mut Random,i:usize) {
    use serde_json::json;
    use std::os::unix::ffi::OsStrExt;
    let file=rng.text();
    let other=rng.text();
    let raw=match rng.next()%6 {
        0=>other.as_bytes().to_owned(),
        1=>format!("{file}/./").into_bytes(),
        2=>[file.as_bytes(),b"\xff"].concat(),
        _=>file.as_bytes().to_owned()
    };
    let archive=Path::new(std::ffi::OsStr::from_bytes(&raw));
    let mut lines=Vec::new();
    for _ in 0..1+rng.next()%4 {
        let names=match rng.next()%8 {
            0=>json!([other]),
            1=>json!(file),
            2=>json!([[file],null,{"name":file}]),
            3=>json!([other,file,file]),
            4=>json!([null,[],1,file]),
            _=>json!([file])
        };
        let flag=match rng.next()%7 {
            0=>json!(null),
            1=>json!("true"),
            2=>json!([false]),
            _=>json!(rng.next()%2==0)
        };
        let reason=rng.pick(&["compiler-artifact","other","compiler-artifact","compiler-artifact"]);
        let row=json!({"reason":reason,"filenames":names,"fresh":flag}).to_string();
        lines.push(match rng.next()%10 {
            0=>format!("{{\"reason\":null,\"fresh\":true,{}", &row[1..]),
            1=>rng.text(),
            2=>format!("{row}x"),
            _=>row
        });
    }
    let output=lines.join(rng.pick(&["\n","\r\n","\n\n"]));
    let want=match archive_fresh(archive,&output) {None=>0,Some(false)=>1,Some(true)=>2};
    let size=output.len()+512;
    let got=k::at_catalogue_fresh(&raw,output.as_bytes(),&mut vec![0;size],
        &mut vec![0;size],&mut vec![0;size]).unwrap();
    assert_eq!(got,want,"freshness {i} archive={archive:?} output={output:?}");
}

fn main() {
    let mut fresh_rng=Random(0x8e0c5f71b633cf02);
    let mut rng=Random(0xb70e83a5cc191112);
    for i in 0..1_000_000 {
        compare_fresh(&mut fresh_rng,i);
        let input=rng.output(i);
        let content=(rng.pick(&["x: src","x: /a /b /a","x: src f\\ x /z\na: second", "x: ", "bad", "x: /w/src \0 x\u{1}"]).to_string(),
            rng.pick(&["","cargo:rerun-if-changed=abc\n","cargo::rerun-if-env-changed=x",
                "cargo::rerun-if-changed=π\ncargo:rerun-if-changed=./π\r\n"]).to_string(),rng.next()%2==0);
        CONTENT.with(|v|*v.borrow_mut()=content);
        if let Err(e)=std::panic::catch_unwind(||compare(&input)) {
            eprintln!("Mismatch at {i} output={input:?} records={:?}",CONTENT.with(|v|v.borrow().clone()));
            std::panic::resume_unwind(e);
        }
    }
    println!("1000000");
}
