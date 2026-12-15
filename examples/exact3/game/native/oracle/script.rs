fn hex(b:&[u8])->String{
    if b.is_empty(){return "-".into()}
    b.iter().map(|x|format!("{x:02x}")).collect()
}
fn record(last:u64,s:&str){
    let line=format!("{last} draw 0\n{s}");
    let result=script(&line);
    let mut v=[last,0,0,0];
    let mut extra=String::from("-");
    let tag=match result{
        Err(e) if e.contains("order lines")=>15,
        Err(_)=>14,
        Ok(a) if a.len()==1=>0,
        Ok(mut a)=>{
            let (tick,event)=a.pop().unwrap();
            v[0]=tick;
            match event {
                Line::Draw(d)=>{v[1]=d.to_bits()as u64;12}
                Line::Args(b)=>{v[1]=b.len()as u64;extra=hex(&b);13}
                Line::Event(e)=>match e {
                    Event::Key(name,d)=>{
                        v[1]=s.find("key").map(|i|3+i+s[i+3..].find(&name).unwrap()).unwrap()as u64;
                        v[2]=name.len()as u64;v[3]=d as u64;1
                    }
                    Event::PointerLock(d)=>{v[1]=d as u64;2}
                    Event::Motion([x,y])=>{v[1]=x.to_bits();v[2]=y.to_bits();3}
                    Event::Wheel([x,y])=>{v[1]=x.to_bits();v[2]=y.to_bits();4}
                    Event::Button(b,d)=>{v[1]=b as u64;v[2]=d as u64;5}
                    Event::Pointer([x,y],p)=>{v[1]=x.to_bits();v[2]=y.to_bits();v[3]=p as u64;6}
                    Event::Focus(d)=>{v[1]=d as u64;7}
                    Event::Size([x,y],scale)=>{v[1]=x.into();v[2]=y.into();v[3]=scale.to_bits();17}
                    Event::Pad(i,p)=>{v[1]=i.into();match p{
                        Pad::Joined(n)=>{v[2]=n.0.into();8}
                        Pad::Left=>9,
                        Pad::Button(b,d)=>{v[2]=b as u64;v[3]=d as u64;10}
                        Pad::Axis(a,value)=>{v[2]=a as u64;v[3]=value.to_bits().into();11}
                    }}
                    _=>panic!()
                }
            }
        }
    };
    let [t,x,y,z]=v;
    println!("script {last} {} {tag} {t} {x} {y} {z} {extra}",hex(s.as_bytes()));
}
fn main(){
    for s in [
        // HOSTLESS
        "","  # comment","a","0","1 bad","1 wheel","1 lock","0 args 1aFF00","0 args +f","1 args 0","1 args g1",
        "1 key k up","0 key キー down #foo","0 lock granted","0 lock lost","0 lock bad","0 focus gained","1 focus off",
        "1 motion -1.5 2e-2","1 motion NaN 0","0 wheel -0 -1","1 button MouseBack down","1 button Unknown up",
        "1 button KeyA up","1 pointer 0 0 move","1 pointer -1 2 cancel","1 pointer 1 2 up","1 pointer 0 0 hover",
        "1 pad 0 joined 255","1 pad 1 joined 256","2 pad 4294967295 left","2 pad 4294967296 left",
        "2 pad 0 button GamepadSouth down","2 pad 1 button GamepadHome up","2 pad 0 button MouseLeft up",
        "1 pad 0 axis GamepadLeftX -0.1","2 pad 3 axis GamepadRightTrigger 3e38","1 pad 3 axis GamepadLeftY inf",
        "2 pad 3 axis GamepadLeftX 1e39","1 pad 1 axis GamepadSouth 1","0 pad 1 axis GamepadLeftY 0.25 extra",
        "1 draw 1e39","1 draw nan","1 draw -1","1 draw -0","1 size 5x3 0.5","1 size 0x2.3 0","1 size 1x1 0.49999999999999994",
        "1 size 4294967296x3 1e308","1 size 3x4 -1","1 size -1x4 1","1 size 1x4x6 1","1 size 1X2 2",
        "18446744073709551615 draw 0","18446744073709551616 draw 0","+1\u{3000}draw\u{a0}1"
    ] {
        let mut last=0;
        if s.is_empty(){record(0,s)}
        for line in s.lines(){
            record(last,line);
            if let Ok(a)=script(line){if let Some((n,_))=a.last(){last=*n}}
        }
    }
    for i in 0..32{record(i,&format!("{} motion -.{} +{}.25e-3",i+1,i,32-i))}
}
