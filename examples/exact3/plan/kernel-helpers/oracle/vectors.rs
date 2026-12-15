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
