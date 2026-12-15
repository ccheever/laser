from pathlib import Path
import shutil
def harvest(game):
    web=game/'web'
    dst=web/'examples/probe'
    dst.mkdir(exist_ok=True)
    shutil.copyfile('oracle/trace.rs',web/'examples/trace.rs')
    def module(name,file,probe):
        stock=(web/file).read_text()
        (dst/(name+'.rs')).write_text(stock+'\npub fn probe(){\n'+probe+'\n}\n')
    module("time","tests/timestamp_placement.rs",'''
        for stamped in [true,false] {println!("placement {stamped} {:?}",run_plain_scenario(stamped));}
        let mut s=make_session();
        for now in [0.,34.,50.,67.,76.,82.,93.] {
            if now==34.{for (name,t) in [("second",28.),("late",-10.),("early",12.)]{press_plain(&mut s,name,Some(t));}}
            if now==50.{press_plain(&mut s,"post",Some(25.));}
            if now==76.{press_plain(&mut s,"wait",Some(80.));}
            let code=s.live(now);
            crate::snapshot("placed",&s,code);
            println!("turn {}",crate::hex(&s.output));
        }
        println!("log {:?}",log_of(&s));
    ''')
    for name,file,inputs,init in [('room','publication_room','0..5','session(i)'),('embed','embed_packets','[0,16,32,64]','session(i)')]:
        module(name,'tests/'+file+'.rs','''
            for i in INPUTS {
                let mut s=INIT;
                let mut b=Bridge::new(&mut s,true);
                if i==2||i==3 {s.bytes=data::encode(&"row0".to_string());assert_eq!(b.omit(&mut s),0);}
                for frame in 0..2 {
                    if frame==1 {assert_eq!(s.advance(1),0);assert_eq!(s.frame(0,1.),0);}
                    for _ in 0..16 {
                        let code=b.take(&mut s);
                        crate::snapshot("packet",&s,code);
                        if s.output.is_empty(){break;}
                        let rows: Vec<HostRecord>=data::decode(&s.output).unwrap();
                        let mut used=4;
                        for row in rows {
                            println!("row {} {} {} {} {}",used,row.kind,row.name.len(),row.payload.len(),row.name);
                            used+=9+row.name.len()+row.payload.len();
                        }
                        assert_eq!(used,s.output.len());
                    }
                }
            }
        '''.replace("INPUTS",inputs).replace("INIT",init))
    module("schema","tests/schema.rs",'''
        let page=schema::render::<MultiMapGame>(7).unwrap();
        println!("page {}",crate::hex(page.as_bytes()));
        let module=Bridge::new(&["go","turn"]).publication(HUD)
            .publication(Publication::<Vec<String>>::named("log"))
            .message_in(Publication::<Choice>::named("choice"))
            .message_out(Publication::<Vec<String>>::named("log")).render::<MultiMapGame>(7).unwrap();
        println!("tables {}",crate::hex(module.strip_suffix(&page).unwrap().as_bytes()));
        println!("clash {:?}",schema::render::<SeededClashGame>(7));
        println!("entry {:?}",schema::render::<EntryClashGame>(7));
        for name in ["go","", "go\\0x","__proto__","exact.dev/test","\\u{feff}route","世","\\u{a0}","\\u{85}","\\u{7f}"]{
            let value=Publication::<u8>::named(name);
            for (slot,b) in [Bridge::new(&[]).publication(value),Bridge::new(&[]).message_in(value),Bridge::new(&[]).message_out(value)].into_iter().enumerate(){
                let result=b.render::<MultiMapGame>(7);
                println!("name {} {} {:?}",slot+1,crate::hex(name.as_bytes()),result.err());
            }
        }
    ''')
    module('guard','tests/guard.rs','''
        for seed in [false,true] {println!("guard {seed} {:?}",inspected(seed));}
        let mut s=Session::new(1,0);
        s.bytes=vec![0;12];
        let c=s.make::<Unnamed>();
        crate::snapshot("poison",&s,c);
    ''')
    module('supplied','tests/supplied.rs','''
        let mut s=Session::new(0,0);
        let args=[encode(&3u32),7u64.to_le_bytes().to_vec()].concat();
        given(&mut s,&args);
        let c=s.make::<Fed>();
        crate::snapshot("plain",&s,c);
        let blob=encode(&Blob{bytes:b"bundle".to_vec()});
        s.bytes=[encode(&1u32),encode(&Blob::ID),encode(&blob),args].concat();
        let c=s.make_supplied::<Fed>();
        crate::snapshot("supplied",&s,c);
        assert_eq!(c,0);
        given(&mut s,b"more");
        let c=s.supply();
        crate::snapshot("supply",&s,c);
        println!("word {}",crate::hex(&s.output));
    ''')
    module("caps","tests/capabilities.rs",'''
        for seed in [false,true]{println!("caps {seed} {:?}",check_exported_threading(seed));}
    ''')
    module("packets","src/bridge.rs",Path("oracle/packets.rs").read_text())
    module("panic","src/panic.rs",Path("oracle/receipt.rs").read_text())
