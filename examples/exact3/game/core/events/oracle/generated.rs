// Seeded grammar differential against the pinned Rust decoders.
#![allow(dead_code)]
use exact_game_core::{data, Data, Player, PlayerInput, Tick};
use data::{DecodeError, Reader, Writer};
include!("grammar.rs");

mod k { include!(env!("EVENTS_ABI")); }

fn damage(bytes: &mut Vec<u8>, x: u32) {
    let n=bytes.len();
    let at=(x>>8) as usize % n.max(1);
    match x%12 {
        0 => bytes.truncate(at),
        1 => bytes.push(255),
        2 if n>0 => bytes[at]^=255,
        3 if n>=4 => {let p=at.min(n-4); bytes[p..p+4].fill(255);}
        4 if n>0 => bytes[at]=x.to_le_bytes()[3],
        5 => bytes.clear(),
        _ => {}
    }
}

fn expected_error(e:&DecodeError, src:&[u8], code:u32, at:usize)->bool{
    match e {
        DecodeError::End{at:p}=>code==1 && at==*p,
        DecodeError::Invalid{at:p,what}=>at==*p && match code {
            2=>matches!(*what,"a length within the bytes"|"a count within the bytes"),
            3=>*what=="UTF-8",
            4=>*what=="a bool",
            8=>*what=="the end of the value",
            10=>*what=="held contact slots must be unique, ordered and down",
            _=>false,
        },
        DecodeError::UnknownVariant{tag,ty}=>{
            let result=match code{
                5=>data::decode::<ContactSlot>(&tag.to_le_bytes()).unwrap_err(),
                6=>data::decode::<PointerPhase>(&tag.to_le_bytes()).unwrap_err(),
                7=>data::decode::<InputKind>(&tag.to_le_bytes()).unwrap_err(),
                _=>return false,
            };
            src.get(at..at+4)==Some(&tag.to_le_bytes()[..]) &&
                result==DecodeError::UnknownVariant{tag:*tag,ty:*ty}
        }
        _=>false
    }
}

fn compare(label:&str,i:u32,src:&[u8],want:Result<Vec<u8>,DecodeError>,got:k::GcBlockResult,dst:&[u8])->bool{
    let ok=match &want{
        Ok(b)=>got.status==0 && got.length as usize==b.len() && dst.starts_with(b),
        Err(e)=>got.length==0 && expected_error(e,src,got.status,got.at as usize)
    };
    assert!(ok,"{label} case {i} bytes {src:02x?} Rust {want:?} K {got:?} {:?}", &dst[..(got.length as usize).min(dst.len())]);
    want.is_ok()
}

fn anchors(a:&Anchors)->Vec<u8>{
    let mut w=Writer::new();
    a.write(&mut w);
    w.into_bytes()
}

// K's rows of an anchors section, read at `at` in the save form (lists
// false) or the frame form (lists true).
struct Rows{primary:Vec<k::GcEventsAnchorRow>,held:Vec<k::GcEventsHeldRow>,read:k::GcEventsRows}

fn rows(src:&[u8],at:usize,lists:bool)->Rows{
    let mut primary=vec![k::GcEventsAnchorRow::default();src.len()/13+1];
    let mut held=vec![k::GcEventsHeldRow::default();src.len()/39+1];
    let read=k::gc_events_rows_read(src,at as u32,true,lists,&mut primary,&mut held).unwrap();
    primary.truncate(read.primary as usize);
    held.truncate(read.held as usize);
    Rows{primary,held,read}
}

fn write(r:&Rows,mode:u32,dst:&mut [u8])->u32{
    k::gc_events_rows_write(&r.primary,r.primary.len() as u32,&r.held,r.held.len() as u32,mode,dst).unwrap()
}

// The save form K writes back from its rows, as a block result.
fn canonical(src:&[u8],dst:&mut [u8])->k::GcBlockResult{
    let r=rows(src,0,false);
    if r.read.status!=0 {return k::GcBlockResult{status:r.read.status,at:r.read.at,length:0};}
    k::GcBlockResult{status:0,at:r.read.at,length:write(&r,0,dst)}
}

fn text(r:&Rows,kind:u32,index:usize,pretty:bool)->String{
    let mut dst=vec![0u8;2048*(1+r.primary.len()+r.held.len())];
    let n=k::gc_events_rows_text(&r.primary,r.primary.len() as u32,&r.held,r.held.len() as u32,kind,index as u32,pretty,&mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}

// Rust's rows of `a` against K's rows of the same bytes: Debug text,
// lookups and both list forms.
fn same_rows(i:u32,a:&Anchors,x:u32){
    let src=anchors(a);
    let r=rows(&src,0,false);
    assert_eq!((r.read.status,r.primary.len(),r.held.len()),(0,a.primary.len(),a.slots.len()),"rows {i} {src:02x?}");
    for (j,row) in a.primary.iter().enumerate(){
        assert_eq!(text(&r,0,j,false),format!("{row:?}"),"text {i}");
        assert_eq!(text(&r,0,j,true),format!("{row:#?}"),"pretty {i}");
    }
    for (j,row) in a.slots.iter().enumerate(){
        assert_eq!(text(&r,1,j,false),format!("{row:?}"),"text {i}");
        assert_eq!(text(&r,1,j,true),format!("{row:#?}"),"pretty {i}");
    }
    assert_eq!(text(&r,2,1,false),format!("{a:?}"),"anchors text {i}");
    assert_eq!(text(&r,2,1,true),format!("{a:#?}"),"anchors pretty {i}");
    let mut both=Writer::new();
    a.primary.encode(&mut both);
    a.slots.encode(&mut both);
    let mut dst=vec![0;both.as_bytes().len()+8];
    let n=write(&r,1,&mut dst[3..]);
    assert_eq!(&dst[3..3+n as usize],both.as_bytes(),"lists {i}");
    let back=rows(&dst[..3+n as usize+2],3,true);
    assert_eq!((back.read.status,back.read.at,back.primary==r.primary,back.held==r.held),(0,3+n,true,true),"frame {i}");
    let mut alone=Writer::new();
    a.primary.encode(&mut alone);
    let n=write(&r,2,&mut dst);
    assert_eq!(&dst[..n as usize],alone.as_bytes(),"primary {i}");
    let player=Player(x.to_be_bytes()[1]);
    for (pl,view) in a.primary.iter().map(|c|(c.0,c.1)).chain([(player,x),(player,0)]){
        let want=a.primary.iter().position(|c|c.0==pl&&c.1==view).map_or(u32::MAX,|j|j as u32);
        assert_eq!(k::gc_events_rows_primary(&r.primary,r.primary.len() as u32,pl.0,view).unwrap(),want,"primary {i}");
    }
    for (pl,view,slot) in a.slots.iter().map(|h|(h.player,h.pointer.view,h.slot)).chain([(player,x,ContactSlot::First),(player,x,ContactSlot::Second)]){
        for slot in [slot,ContactSlot::First,ContactSlot::Second]{
            let want=a.slot_anchor(pl,view,slot);
            let got=k::gc_events_rows_find(&r.held,r.held.len() as u32,pl.0,view,slot as u32).unwrap();
            assert_eq!(want,(got!=u32::MAX).then(||[r.held[got as usize].ax,r.held[got as usize].ay]),"find {i}");
        }
    }
}

// The sample row K admits for one pointer.
fn sample(pl:Player,slot:ContactSlot,p:&Pointer)->k::GcEventsHeldRow{
    let (o,d)=p.ray.map_or(([0;3],[0;3]),|r|(r.origin,r.direction));
    k::GcEventsHeldRow{player:pl.0,slot:slot as u32,x:p.position[0],y:p.position[1],width:p.view_size[0],height:p.view_size[1],
        view:p.view,phase:p.phase as u32,ray:u8::from(p.ray.is_some()),ox:o[0],oy:o[1],oz:o[2],dx:d[0],dy:d[1],dz:d[2],ax:0,ay:0,owned:0}
}

fn main(){
    let mut seed=0x9e3779b9u32;
    let mut counts=[0usize;6];
    let mut dst=[0u8;2048];
    let mut n=0;
    let mut w=Writer::new(); <Vec<u8>>::shape().encode(&mut w); let schema=w.into_bytes();
    let mut nodes=vec![0;schema.len()*8+8];
    for i in 0..1_000_000u32 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let x=seed;
        let pl=Player(x.to_be_bytes()[0]);
        let name=match i%7 {0=>String::new(),1=>"exact.dev/\n\0".to_owned(),2=>"λ🍀\r\n".to_owned(),
           3=>"exact.dev/A".to_owned(),4=>"\u{1f}".repeat((x%64) as usize),_=>format!("{x}")};
        let payload=data::encode(&name.as_bytes().to_vec());
        let msg=Inbound{topic:name.clone(),payload:payload.clone()};
        let p=Pointer{position:[x as i32,-7],view_size:[x,0],view:x.rotate_left(9),
            phase:[PointerPhase::Down,PointerPhase::Move,PointerPhase::Up,PointerPhase::Cancel][(x>>15) as usize%4],
            ray:(x&32!=0).then_some(Ray{origin:[0,1,-1],direction:[i32::MIN,x as i32,0]})};
        let slot=if x&256==0{ContactSlot::First}else{ContactSlot::Second};
        let kind=match i%8 {
            0=>InputKind::Pressed(name.clone()),1=>InputKind::Released(name.clone()),
            2=>InputKind::Axis(name.clone(),[f32::from_bits(x),-0.0]),
            3=>InputKind::Pointer(p),4=>InputKind::Arguments(payload.clone()),
            5=>InputKind::Message(msg.clone()),6=>InputKind::Content{resource:x.into(),digest:u64::MAX},
            _=>InputKind::Contact(slot,p),
        };
        let mut bytes=data::encode(&kind);
        if i%17==0 {bytes[..4].copy_from_slice(&(i%256).to_le_bytes());}
        damage(&mut bytes,x.rotate_left(8));
        let want=data::decode::<InputKind>(&bytes).map(|k|data::encode(&k));
        let got=k::gc_events_codec(&bytes,true,&mut dst).unwrap();
        counts[0]+=usize::from(compare("kind",i,&bytes,want,got,&dst));

        let mut a=Anchors::default();
        if x&8!=0 {a.primary.push(ContactAnchor(pl,p.view,p.position));}
        let mut down=p;
        down.phase=PointerPhase::Down;
        if x&16!=0 {a.admit(pl,slot,down,x&1==1);}
        if x&1024!=0 {a.primary.push(ContactAnchor(Player(x.to_be_bytes()[2]),x>>3,[-(x as i32),i32::MIN]));}
        let src=anchors(&a);
        let mut r=rows(&src,0,false);
        assert_eq!(r.read.status,0,"rows {i} {src:02x?}");
        let seen=a.admit(pl,slot,p,x&2==0);
        let count=r.held.len() as u32;
        r.held.push(k::GcEventsHeldRow::default());
        let ans=k::gc_events_rows_admit(&mut r.held,count,&[sample(pl,slot,&p)],x&2==0).unwrap();
        assert_eq!((ans.status,ans.at),(0,u32::from(seen)),"admit {i} {src:?} {p:?}");
        r.held.truncate(ans.held as usize);
        let written=write(&r,0,&mut dst);
        assert_eq!(&dst[..written as usize],anchors(&a).as_slice(),"admit {i} {src:02x?} {p:?}");
        if i%4==0 {same_rows(i,&a,x);}
        let mut raw=anchors(&a);
        damage(&mut raw,x);
        let mut reader=Reader::new(&raw);
        let want=Anchors::read(&mut reader).and_then(|a|{reader.finish()?;Ok(anchors(&a))});
        let got=canonical(&raw,&mut dst);
        counts[1]+=usize::from(compare("anchors",i,&raw,want,got,&dst));

        let event=InputEvent{at:Tick(x.into()),player:pl,kind};
        let mut state=Pending::default();
        if x&1!=0 {state.queue.push(event.clone());}
        if x&2!=0 {state.contacts.push(ContactState(pl,p.view,true));}
        if x&4!=0 {state.presses.push(Press(pl,name.clone(),Tick(0)));}
        if x&64!=0 {state.held.push(Held{player:pl,actions:vec![name.clone()],axes:vec![Axis{name:name.clone(),value:[-0.0,f32::from_bits(x)]}]});}
        let mut w=Writer::new();
        let version=if i%3==0{3}else{5};
        if version==3 {state.held.encode(&mut w);state.queue.encode(&mut w);} else {state.encode(&mut w);}
        let moves=if x&128!=0 {vec![event]} else {vec![]};
        if !moves.is_empty() {moves.encode(&mut w); a.write(&mut w);}
        let mut saved=w.into_bytes();
        damage(&mut saved,x.rotate_left(19));
        let want=Pending::read(&saved,version).map(|(pending,moves,anchors)|{
            let mut out=Writer::new();pending.write(&moves,&anchors,&mut out);out.into_bytes()
        });
        let got=k::gc_events_pending(&saved,version,true,false,&mut dst).unwrap();
        counts[2]+=usize::from(compare("pending",i,&saved,want,got,&dst));
        let want=Pending::read(&saved,version).map(|(pending,_,_)|{
            let mut out=Writer::new();pending.hash_encode(&mut out);out.into_bytes()
        });
        let got=k::gc_events_pending(&saved,version,true,true,&mut dst).unwrap();
        compare("hash",i,&saved,want,got,&dst);
        let mut vw=Writer::new();
        if x&512!=0 {a.primary.push(ContactAnchor(pl,p.view,p.position));}
        state.write(&moves,&a,&mut vw);
        let vbytes=vw.into_bytes();
        let now=match i%5 {0=>u64::from(x)+1,1=>u64::from(x),_=>0};
        let vcode=match state.validate(Tick(now),&moves,&a.primary){
            Ok(())=>0,
            Err(DecodeError::Invalid{at:0,what})=>match what.split_whitespace().next().unwrap(){
                "pending"=>11,"at"=>12,"held"=>13,"press"=>14,"duplicate"=>15,_=>panic!("{what}"),
            },
            Err(e)=>panic!("{e:?}"),
        };
        let vgot=k::gc_events_validate(&vbytes,now,true).unwrap();
        assert_eq!(vgot,vcode,"validate {i} now={now} bytes={vbytes:02x?}");
        counts[5]+=usize::from(vcode==0);

        let mut message=data::encode(&msg);
        damage(&mut message,x.rotate_left(27));
        let m=data::decode::<Inbound>(&message);
        let len=k::gc_inbound_value(&message,&mut dst).unwrap();
        assert_eq!(m.as_ref().ok().map(|m|m.payload.as_slice()),dst.get(..len as usize),"message {i} {message:?}");
        counts[3]+=usize::from(m.is_ok());
        let mut payload=payload;
        damage(&mut payload,x.rotate_left(4));
        let want=data::decode::<Vec<u8>>(&payload);
        let check=k::gc_events_value(&schema,&payload,&mut nodes).unwrap();
        assert_eq!(want.is_ok(),check.code==0,"value {i} {payload:?} {want:?} {check:?}");
        counts[4]+=usize::from(want.is_ok());
        assert_eq!(k::gc_development_topic_reserved(name.as_bytes()).unwrap(),exact_game_core::development::topic_reserved(&name),"topic {i} {name:?}");
        let mut topics=Writer::new();topics.len(1);topics.str(&name);
        let mut indices=[99];
        let found=k::gc_development_select(topics.as_bytes(),b"A",&mut indices).unwrap();
        assert_eq!((found.status,found.length,indices[0]),if name=="exact.dev/A"{(0,1,0)}else{(0,0,99)},"selection {i} {name:?}");
        n+=1;
    }
    for (name,ok) in ["kind","anchors","pending","message","value","validate"].iter().zip(counts){
        assert!(ok>0 && ok<n);
        println!("generated {name} {n} accepted {ok} refused {}",n-ok);
    }
    for name in ["contact_admit","hash","topic","select"] {println!("generated {name} {n}");}
}
