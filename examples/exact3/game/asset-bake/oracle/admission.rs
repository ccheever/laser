use crate::hex;
use exact_game_asset_bake::Seed;

pub fn harvest(){
    names();
    driver_errors();
    for (_,mut i,_) in cases(){
        if !refusals(&i,Seeds::default()).iter().any(|r|r.fault.id=="A-collision"){continue;}
        i.declared.push(i.declared[1].clone());
        // Keep the unchecked-ID seed at the admission boundary. The stock
        // catalogue writer asserts if it receives colliding handles.
        i.declared.push(declared("missing.png",1,&[],10));
        for (ignore,unchecked,seed) in [(false,false,Seeds::default()),(true,false,Seeds::seeded(Seed::CodeSoundsIgnored)),(false,true,Seeds::seeded(Seed::IdsUnchecked))]{
            let count=refusals(&i,seed).iter().filter(|r|r.fault.id=="A-collision").count();
            let mut text=vec![];
            let mut rows=vec![];
            for (path,code) in i.declared.iter().map(|a|(&a.path,a.code)).chain(i.files.iter().map(|(p,_)|(p,false))){
                let begin=text.len();
                text.extend(path.as_bytes());
                for v in [begin as u32,text.len()as u32,code as u32]{rows.extend(v.to_le_bytes());}
            }
            println!("collision {ignore} {unchecked} {count} {} {}",hex(&text),hex(&rows));
        }
    }
    for k in [0,1,2,3,4,5,6]{
        for fact in ["frames","size","ticks","frams","cell","sizes"]{
            for code in [true,false]{
                let mut a=declared("absent.png",k,&[fact],1);
                a.code=code;
                let i=inputs(vec![],vec![a],vec![]);
                let r=refusals(&i,Seeds::default());
                let verdict=r.iter().find(|e|e.fault.id=="A-fact").map_or(0,|e|if e.fault.message.contains("fact of"){2}else{1});
                let bits=if code{8}else{exact_game_asset::FACT_NAMES.iter().position(|&n|n==fact).map_or(u32::MAX,|i|8|(1<<i))};
                println!("factcheck {k} {code} {verdict} {} {bits}",hex(fact.as_bytes()));
            }
        }
    }
    for k in [1,2,4,5]{
        for (have,whole) in [(0,false),(1,false),(1,true),(2,false)]{
            let path=if have==2{"test.wav"}else{"test.png"};
            let mut files=match have{0=>vec![],1=>vec![(path,picture(8,4,1))],_=>vec![(path,thud())]};
            if whole{files.push(("test.png.import",b"tiles\ngrid 2 1\n".to_vec()));}
            let i=inputs(files,vec![declared(path,k,&[],2)],vec![]);
            let r=refusals(&i,Seeds::default());
            let verdict=match r.first(){
                None=>0, Some(e) if e.fault.id=="A-missing"=>1,
                Some(e) if e.fault.message.contains("and the file is")=>2,
                Some(e) if e.fault.message.contains("a sprite draws")=>3,
                Some(e) if e.fault.message.contains("do not keep it whole")=>4,
                Some(e)=>panic!("{}",e.fault.message),
            };
            println!("namecheck {k} {have} {whole} {verdict}");
        }
    }
    for name in ["post","board","bord","","Board","board#post"]{
        let path=format!("art/sign.png#{name}");
        let i=inputs(vec![sign(),("art/sign.png.import",SIGN.to_vec())],vec![declared(&path,3,&[],1)],vec![]);
        let r=refusals(&i,Seeds::default());
        let status=r.first().map_or(0,|e|if e.fault.id=="A-missing"{1}else{2});
        println!("rectcheck {status} {}",hex(path.as_bytes()));
    }
}

// Preserve the whole refusal from the stock bake before rendering it.
// A second operation in the same request has identical text but comes
// from code. It cannot generate a duplicate missing-name error.
fn names(){
    for (want,path,have,whole,named) in [
        (1,"tile.png",0,false,false),(2,"tile.png",1,false,false),
        (1,"tile.png",1,true,false),(4,"tile.png",1,false,false),
        (5,"tile.png",1,false,false),(4,"tile.png",1,true,false),
        (3,"tile.wav#foo",2,false,false),(3,"tile.png#foo",1,false,false),
        (3,"tile.png#bord",1,false,true),(3,"tile.png#board",1,false,true),
        (3,"tile.png#absent",0,false,false),(1,"tile.wav",2,false,false),
        (1,"tile.png",1,false,false),
    ]{
        let key=path.split('#').next().unwrap();
        let mut files=match have{0=>vec![],1=>vec![(key,picture(8,8,3))],_=>vec![(key,thud())]};
        if whole{files.push(("tile.png.import",b"tiles\ngrid 2 1\n".to_vec()));}
        if named{files.push(("tile.png.import",SIGN.to_vec()));}
        let i=inputs(files,vec![declared(path,want,&[],4)],vec![]);
        let result=refusals(&i,Seeds::seeded(Seed::NearestNone));
        assert!(result.len()<=1);
        let code=match result.first().map(|r|r.fault.id){
            None=>0,Some("A-missing")=>1,Some("A-kind") if want==3=>5,
            Some("A-kind") if whole=>3,Some("A-kind") if want==4=>4,Some("A-kind")=>2,
            Some("A-rect") if named=>8,Some("A-rect")=>7,_=>panic!("{result:?}")
        };
        println!("admit {want} {have} {whole} {named} {code} {} {}",hex(path.as_bytes()),hex(key.as_bytes()));
        if let Some(r)=result.first(){
            let arg=match code{1=>"assets",3=>"tiles",7|8=>path.split('#').nth(1).unwrap(),_=>""};
            name_error(code,want,have,key,arg,&r.fault);
        }
    }
    for (want,fact) in [(1,"frams"),(1,"ticks"),(2,"frames"),(3,"size"),(4,"ticks"),(5,"size")] {
        let i=inputs(vec![],vec![declared("absent.png",want,&[fact],1)],vec![]);
        let r=refusals(&i,Seeds::seeded(Seed::NearestNone));
        name_error(if fact=="frams"{9}else{10},want,0,fact,"",&r[0].fault);
    }
    let cfg=format!("rect \"{}\" 0 0 2 2\nrect \"{}\" 2 2 2 2\n",ONE_ID[0],ONE_ID[1]);
    let i=inputs(vec![sign(),("art/sign.png.import",cfg.into_bytes())],vec![declared("art/sign.png#test",3,&[],4)],vec![]);
    let result=refusals(&i,Seeds::default());
    let r=result.iter().find(|r|r.fault.id=="A-collision").unwrap();
    name_error(6,3,1,ONE_ID[0],"",&r.fault);
}
fn name_error(code:u32,want:u8,have:u32,name:&str,arg:&str,f:&exact_game_asset_bake::Fault){
    let id=["","A-missing","A-kind","A-collision","A-rect","A-fact"].iter().position(|id|*id==f.id).unwrap();
    println!("nameerror {code} {want} {have} {id} {} {} {} {}",hex(name.as_bytes()),hex(arg.as_bytes()),
        hex(f.message.as_bytes()),hex(f.fix.as_bytes()));
}

fn issue(code:u32,flags:u32,line:u32,first:u64,second:u64,name:&str,arg:&str,file:&str,r:&Refusal){
    let f=&r.fault;
    let id=["","A-setting","A-missing","A-model-picture","A-syntax","A-collision","A-budget","A-model"]
        .iter().position(|id|*id==f.id).unwrap();
    let where_line=if code==8 {0}else{r.line};
    println!("bakeissue {code} {flags} {line} {first} {second} {id} {where_line} {} {} {} {} {}",
        hex(name.as_bytes()),hex(arg.as_bytes()),hex(file.as_bytes()),hex(f.message.as_bytes()),hex(f.fix.as_bytes()));
}

fn driver_errors(){
    for (code,kind,path,flags,body) in [
        (1,1,"tiles.png",1,"// sheet\npack-pcm"),
        (1,5,"tree.glb",1,"pack-pcm"),
        (2,5,"tree.glb",4,"grid 2 1"),
        (2,2,"test.wav",16,"filter linear"),
        (3,2,"test.wav",0,"group \"camp\""),
        (4,1,"tiles.png",6,"aseprite \"test.json\" timeline \"hero\"\ngrid 2 1"),
        (5,0,"lost.png",0,"grid 2 1"),
    ]{
        let side=format!("{path}.import");
        let mut files=vec![(side.as_str(),body.as_bytes().to_vec())];
        if kind!=0{files.push((path,vec![]));}
        let r=refusals(&inputs(files,vec![],vec![]),Seeds::default());
        assert_eq!(r.len(),1,"{path} {body} {r:?}");
        issue(code,kind,r[0].line,0,0,path,"","",&r[0]);
        println!("importaction {kind} {flags} {code} {}",hex(if code==3{b"camp"}else{b"start"}));
    }
    for (flags,body,op) in [(0,"",17),(2,"aseprite \"missing.json\" timeline \"hero\"",16)]{
        let i=inputs(vec![("tile.png",picture(8,8,1)),("tile.png.import",body.as_bytes().to_vec())],vec![],vec![]);
        let r=refusals(&i,Seeds::default());
        if op==16 {assert!(r[0].fault.message.contains("missing JSON export"));}else{assert!(r.is_empty());}
        println!("importaction 1 {flags} {op} {}",hex(b"start"));
    }
    let r=refusals(&inputs(vec![("manifest",vec![255])],vec![],vec![]),Seeds::default());
    issue(7,0,0,0,0,"","","",&r[0]);
    for (_,i,(id,_,_,_)) in cases(){
        if id!="A-collision"{continue;}
        let r=refusals(&i,Seeds::default());
        let (old,new)=(&i.declared[0],&i.declared[1]);
        let digest=exact_game_core::data::fnv1a(new.path.as_bytes());
        issue(8,new.code as u32,old.line,digest,0,&new.path,&old.path,&old.file,&r[0]);
    }
    for (code,body) in [(9,"pool 8\nlimit 4"),(10,"pool 1"),(12,"delivered 1000"),(13,"delivered \"start\" 1000")]{
        let i=inputs(vec![("art/a.png",picture(100,100,1)),("art/b.png",picture(100,100,2)),
            ("manifest",format!("layer 128\n{body}\n").into_bytes())],
            vec![declared("art/a.png",1,&[],1),declared("art/b.png",1,&[],2)],vec![]);
        let rows=refusals(&i,Seeds::default());
        assert!(!rows.is_empty());
        for r in rows{
            let msg=&r.fault.message;
            let class=msg.contains("linear") as u32;
            if code==9{issue(code,class,0,8,4,"","","",&r);}
            if code==10{issue(code,class,0,1,2,"start","","",&r);}
            if code>=12{
                let total=msg.split_once(" delivers ").unwrap().1.split(' ').next().unwrap().parse().unwrap();
                let largest=msg.split_once("largest records: ").unwrap().1;
                issue(code,0,0,total,1000,if code==12{""}else{"start"},largest,"",&r);
            }
        }
    }
}
