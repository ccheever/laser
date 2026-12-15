use exact_plan_kernel_helpers as kh;
use kh::uses::Uses;

fn mask(u: Uses) -> u64 {
    u.iter().fold(0, |bits, c| bits | (1 << c as u32))
}

fn emit(group: &str, data: &[u8], result: u64, expected: &[u8]) {
    let hex = |s: &[u8]| s.iter().map(|b| format!("{b:02x}")).collect::<String>();
    println!("{group}\t{}\t{result}\t{}", hex(data), hex(expected));
}

fn grants() {
    let test = |s: &str| emit("grant",s.as_bytes(),mask(Uses::NONE.with_grants(s)),b"");
    for policy in ["user-presence","biometry-any","biometry-current-set","device-credential"] {
        for optional in ["", " optional"] {
            test(&format!("secret.keep token {policy}{optional}\ndevice.local-auth purpose.lock"));
        }
    }
    for line in ["","secret.keep token","device.local-auth purpose.lock","net.fetch https://example.test",
        "fs.read app:/data\nfs.write app:/data","  sqlite.open app:/data/notes.db\n",
        "auth.session https://example.test","auth.callback app:/oauth",
        "secret.keep a user-presence optional optional","secret.keep a nonsense",
        "secret.keep a user-presence apple.orWatch android.strongBox",
        "doc.keep","net.dns-sd x","net.listen\tx","browser.automation","payment.google-pay",
        "payment.apple-pay a","surface.read x","surface.write x","runtime.x","env.launch x",
        "process.spawn x","env.read login:x","secret.hold a","auth.sessionx","\u{3000}sqlite.open\r\n",
        "surface.read","doc.keep x","net.dns-sd\tx","env.read x","\n #comment"] {test(line)}
    let pool=["auth.session x","secret.keep a user-presence","sqlite.open a","runtime.x","env.launch x","fs.write foo"];
    let mut seed=0x5ea1u32;
    for _ in 0..16 {
        let mut lines=vec![];
        for _ in 0..4 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            lines.push(pool[seed as usize % pool.len()]);
        }
        test(&lines.join("\n"));
    }
}
fn main(){
    grants();
    panels();
    regions();
    scans();
    extra();
}

mod pack;
use exact_plan::{Plan,BindingsRow,BindingKind,asm::Asm,builder::PlanBuilder};
use exact_kernel_style::{PropId as P};
fn binding(b:&mut PlanBuilder,id:P,s:&str)->BindingsRow{
    let mut a=Asm::new();
    a.str(b.str(s));
    BindingsRow{kind:BindingKind::Prop,id:id as u16,expr:b.code(a),written:true}
}
fn panel(p:&Plan) {
    let ids:Vec<u8>=kh::panel_sites(p).iter().flat_map(|i|i.0.to_le_bytes()).collect();
    emit("panel",&pack::plan(p,&[]),kh::wakelock_bound(p) as u64 +2*kh::bound_prop(p,P::AccessibilityRole) as u64,&ids);
}
fn panels(){
    panel(&Plan::default());
    for flags in 0..16 {
        let mut b=PlanBuilder::new(exact_kernel_style::SCHEMA_DIGEST,1);
        let mut key=binding(&mut b,P::NavigationKey,"x");
        let back=binding(&mut b,P::NavigationBack,"go");
        let role=binding(&mut b,P::AccessibilityRole,"tabpanel");
        let other=binding(&mut b,P::AccessibilityRole,"tablist");
        let wake=binding(&mut b,P::Wakelock,"screen");
        let root=b.node(0,None,None,0,&[key,back],&[],None);
        if flags&1!=0 {key.kind=BindingKind::Style;}
        let child=b.node(0,Some(root),None,0,&[key],&[],None);
        let mut roles=vec![];
        if flags&2!=0{roles.push(other);}
        roles.push(role);
        if flags&4!=0{roles.push(wake);}
        b.node(0,Some(child),None,0,&roles,&[],None);
        if flags&8!=0{b.node(0,Some(root),None,1,&[role],&[],None);}
        panel(b.plan());
    }
}
fn regions() {
    use exact_plan::{RegionKind,TypeKind};
    let mut b=PlanBuilder::new(exact_kernel_style::SCHEMA_DIGEST,1);
    let role=binding(&mut b,P::AccessibilityRole,"tabpanel");
    let key=binding(&mut b,P::NavigationKey,"k");
    let back=binding(&mut b,P::NavigationBack,"go");
    let root=b.node(0,None,None,0,&[key,back],&[],None);
    let (_,outer)=b.region(RegionKind::When,Some(root),None,0,key.expr,key.expr,1);
    let (_,inner)=b.region(RegionKind::When,None,Some(outer[0]),0,key.expr,key.expr,1);
    let ty=b.primitive(TypeKind::Number);
    let d=b.derive("role",ty,role.expr);
    let mut a=Asm::new();
    a.load_derive(d);
    let alias=BindingsRow{expr:b.code(a),..role};
    b.node(0,None,Some(inner[0]),0,&[alias],&[],None);
    b.node(0,None,Some(outer[0]),1,&[role],&[],None);
    b.node(0,None,None,1,&[role],&[],None);
    let mut plan=b.plan().clone();
    panel(&plan);
    plan.derives[0].unsettled=true;
    panel(&plan);
}

fn scan(p:&Plan){
    use kh::{uses::*,activation::*};
    let mut flags=mask(uses(p));
    for (i,v) in [runs_sounds(p),uses_midi(p),keeps_midi(p),uses_picture_in_picture(p),chooses_locale(p),svg_filters(p),svg_islands(p),runtime_kept(p),offers_tools(p)].into_iter().enumerate(){
        flags|=(v as u64)<<(40+i);
    }
    emit("scan",&pack::plan(p,&[]),flags,b"");
}
fn scans(){
    use exact_plan::{EventKind as E,TypeKind,Stdlib as F,SequencesRow};
    use exact_kernel_style::{StyleId as S,NodeType as N};
    let new=||PlanBuilder::new(exact_kernel_style::SCHEMA_DIGEST,1);
    scan(&Plan::default());
    for keep in [false,true]{
        let mut b=new();
        let number=b.primitive(TypeKind::Number);
        let hud=b.record("Hud",&[("count",number)]);
        let world=b.str("world");
        let mut argument=Asm::new();
        argument.str(world);
        let a=b.code(argument);
        let r=b.resource("hud","exactSurface",&[a],hud,None);
        b.surface("world",&[]);
        if keep { b.set_resource_keep(r); }
        b.node(0,None,None,0,&[],&[],None);
        scan(&b.finish().unwrap());
    }
    for source in ["exactViewport","exactDelivery","exactTime","exactMidi","exactCanvasPerformance","exactSurface","other"]{
        let mut b=new();
        let n=b.primitive(TypeKind::Number);
        b.resource("r",source,&[],n,None);
        scan(b.plan());
    }
    for face in ["{}","null","[]","bad",r#"{"doors":false}"#,r#"{"doors":[]}"#,r#"{"doors":["mobile"]}"#,r#"{"doors":[0,"w\u0065b"]}"#,r#"{"doors":["web"],"doors":[]}"#] {
        let mut b=new();
        b.tool("x","", [false;3],"",exact_plan::ActionsId(0),[None;3]);
        let id=b.str(face);
        let mut p=b.plan().clone();
        p.tools[0].face=id;
        scan(&p);
    }
    for (id,s) in [(P::Markup,"markdown"),(P::Markup,"plain"),(P::Markup,"?"),(P::HeightDragFor,""),(P::TransformDragFor,""),(P::ReorderFor,""),(P::SharedElement,""),(P::Virtualized,"false"),(P::Virtualized,"?"),(P::BackgroundMaterial,""),(P::DecorationStyles,r#"{"a":[[57,3],[141],[155],[null],[4294967296]],"b":false}"#),(P::DecorationStyles,"{"),(P::ListStyle,""),(P::Dataset,""),(P::Dataset,"exact-gesture"),(P::AccessibilityControls,""),(P::Tip,""),(P::Tip,"x"),(P::Type,"date"),(P::Type,"time"),(P::Type,"datetime-local"),(P::Hatch,""),(P::Src,""),(P::Datetime,"")]{
        let mut b=new();
        let mut row=binding(&mut b,id,s);
        if s=="?" || s=="false"{
            let mut a=Asm::new();
            if s=="false" {a.bool(false);}
            row.expr=b.code(a);
        }
        b.node(0,None,None,0,&[row],&[],None);
        scan(b.plan());
    }
    for accept in ["",", ,"," Image/png ,VIDEO/*,","image/png,text/plain","?"]{
        let mut b=new();
        let ty=binding(&mut b,P::Type,"file");
        let mut row=binding(&mut b,P::Accept,accept);
        if accept=="?" {row.expr=b.code(Asm::new());}
        b.node(0,None,None,0,&[ty,row],&[],None);
        scan(b.plan());
    }
    for id in [S::GridAutoFlow,S::JustifyItems,S::BackdropFilter,S::TextTransform,S::ContentTransition,S::ClipPath,S::Animation,S::ExitAnimation,S::BoxShadow,S::BackgroundImage,S::MaskImage,S::TextShadow,S::CornerShape,S::Rotate,S::RotateAxis,S::SymbolPalette,S::TextStrokeColor,S::TextStrokeWidth,S::DragTimeline,S::TimelineScope,S::ScrollTimelineName,S::ViewTimelineInset,S::Transition,S::LayoutTransition]{
        for text in if matches!(id,S::Transition|S::LayoutTransition){&["none"," none ","","spring","fast","?"][..]}else{&["x"][..]}{
            let mut b=new();
            let mut row=binding(&mut b,P::Tip,text);
            row.kind=BindingKind::Style;
            row.id=id as u16;
            if *text=="?" {row.expr=b.code(Asm::new());}
            b.node(0,None,None,0,&[row],&[],None);
            scan(b.plan());
        }
    }
    for n in [N::SvgMask,N::SvgFilter,N::Canvas,N::WebView,N::NativeView,N::Svg,N::SvgPath,N::View]{
        let mut b=new();
        let mut row=binding(&mut b,P::Tip,"x");
        row.kind=BindingKind::Style;
        row.id=S::Filter as u16;
        b.node(n as u8,None,None,0,if matches!(n,N::Svg|N::SvgPath|N::View){std::slice::from_ref(&row)}else{&[]},&[],None);
        scan(b.plan());
    }
    for e in [E::Midimessage,E::Longpress,E::Swipeleft,E::Swiperight,E::Panrelease,E::Detentrelease,E::Pancancel,E::Heightrelease,E::Transformgeometry,E::Transformrelease,E::Reorderdrop,E::Reachstart,E::Reachend,E::Drop,E::Dragenter,E::Dragleave,E::Paste,E::Press]{
        let mut b=new();
        b.node(0,None,None,0,&[],&[(e,exact_plan::ActionsId(0),&[])],None);
        scan(b.plan());
    }
    for name in ["saveFile","share","showPicker","showOpenFilePicker","showDirectoryPicker","showSaveFilePicker","requestPermission","playSound","playSounds","stopSounds","setSounds","sendMIDI","requestMIDIAccess","requestPictureInPicture","setLocale","other"] {
        let mut b=new();
        let mut a=Asm::new();
        a.bool(false).command(b.str(name),0);
        let c=b.code(a);
        b.action("x",&[],&[],c);
        scan(b.plan());
    }
    for f in [F::Frame,F::RangeFrame,F::Measure,F::ElementFromPoint,F::ElementsFromPoint,F::QuerySelectorAll,F::FormatDay,F::FormatDecimal,F::FormatDate,F::FormatNumber,F::ToFixed,F::FormatTime,F::ToLowerCase,F::ToUpperCase] {
        let mut b=new();
        let mut a=Asm::new();
        a.call(f);
        let c=b.code(a);
        b.action("x",&[],&[],c);
        scan(b.plan());
        if f==F::FormatTime{let mut p=b.plan().clone();p.format=Some(exact_plan::SlotsId(0));scan(&p);}
    }
    for clock in ["","port"] {
        let mut b=new();
        let c=binding(&mut b,P::Tip,clock).expr;
        let name=b.str("x");
        b.sequence(SequencesRow{name,gated:false,gate:c,keyed:false,key:c,tracks:c,bpm:c,from:c,count_in:c,clock:c,clock_out:c,ended:None});
        scan(b.plan());
    }
    let mut b=new();
    b.str("env(viewport-segment-right)");
    b.sound("a",1,44100,1,"");
    b.keyframes("a","none");
    let mut p=b.plan().clone();
    p.router=Some(exact_plan::SlotsId(1));
    scan(&p);
    use kh::uses::Capability;
    let mut set=Uses::NONE;
    for c in Capability::ALL{
        let u=Uses::NONE.with(c);
        emit("cap",c.name().as_bytes(),c as u64,u.to_string().as_bytes());
        set=set.with(c);
    }
    emit("display",b"",mask(set),set.to_string().as_bytes());
    let fetch=Uses::NONE.with_grants("net.fetch https://example.test");
    let sql=Uses::NONE.with_grants("  sqlite.open app:/data/notes.db\n");
    emit("beyond",&mask(fetch).to_le_bytes(),mask(sql),sql.beyond(fetch).to_string().as_bytes());
}
fn extra(){
    use exact_plan::{Code,Stdlib};
    use kh::uses::{Units,uses_units};
    struct More(Plan,Code);
    impl Units for More {
        fn plan(&self)->&Plan{&self.0}
        fn each_unit(&self,f:&mut dyn FnMut(Code)){f(self.1);}
    }
    let mut b=PlanBuilder::new(exact_kernel_style::SCHEMA_DIGEST,1);
    let mut a=Asm::new();
    a.call(Stdlib::Measure).command(b.str("share"),0);
    let c=b.code(a);
    let x=More(b.plan().clone(),c);
    emit("units",&pack::plan(x.plan(),&[c]),mask(uses_units(&x)),b"");
    for s in ["","IO","unknown"," text_transform"] {
        emit("unknown",s.as_bytes(),kh::uses::Capability::from_name(s).map_or(u32::MAX,|c|c as u32) as u64,b"");
    }
}
