thread_local! {
    static CURRENT:std::cell::RefCell<String>=const{std::cell::RefCell::new(String::new())};
    static VISITS:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};
}
fn row(op:u32,s:&[u8],x:&[u8],answer:&[u8]){
    assert_eq!(op,17);
    let mut dst=[0;2048];
    let n=crate::k::forma_color(s,x,&mut [0;128],&mut [0;4096],&mut [0;512],&mut [0;512],&mut dst).unwrap() as usize;
    assert!(n<=dst.len()&&dst[..n]==*answer,"seed 5729 text {:?}, replies {x:?}, Rust {answer:?}, K {:?}",
            CURRENT.with_borrow(Clone::clone),&dst[..n.min(dst.len())]);
    if u32::from_le_bytes(answer[..4].try_into().unwrap())<10 {VISITS.set(VISITS.get()+1)}
}
pub(super) fn stress(){
    let mut seed=5729u32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);(seed>>8) as usize};
    let fns=["rgb","rgba","lab","lch","oklch","oklab","hsl","hsla","hwb","color","color"];
    let spaces=["srgb","rec2100-pq","rec2100-linear","rec2100-hlg","display-p3","xyz","oklab","lab","hsl","oklch","lch","hwb","a98-rgb","xyz-d50","display-p3-linear"];
    let values=["1","-0","50%","0.15","100%","-1%","12.2deg","0.1turn","n","calc(2 * 0.1)","min(n,2)","max(1%,2%)","clamp(1, n, 3)","none","a","b","h","l","r","g","alpha","1e12","calc(2 / 0)","calc(0 / 0)","caption","unknown","**","0.02grad","0.5rad","calc(3 - 2 * 2)"];
    let colors=["red","blue","transparent","white","currentcolor","accent","pair","role","#000","#aaa","#ff00ee80","rgb(22 63 2)","hsl(170 0% 0%)","oklch(0.4 0.3 70)","color(display-p3 0.6 0.3 0.1)","light-dark(#abc,#123)","contrast-color(red)","-exact-platform-color(ios bgColor, white)"];
    let pct=[""," 0%"," 100%"," 25.2%"," 30%"," 105%"," calc(30% / n)"," calc(n * 20%)"];
    let methods=[""," shorter hue"," longer hue"," increasing hue"," decreasing hue",""];
    for i in 0..1_100_000 {
        if VISITS.get()>=1_000_000 {break}
        let f=fns[next()%fns.len()];
        let sp=spaces[next()%spaces.len()];
        let mut arg=||values[next()%values.len()];
        let (a,b,c,d)=(arg(),arg(),arg(),arg());
        let (left,right)=(colors[next()%colors.len()],colors[next()%colors.len()]);
        let mut s=match i%10{
            0=>format!("{f}({a}, {b}, {c}, {d})"),
            1=>format!("{f}({a} {b} {c})"),
            2=>format!("{f}(from {left} {a} {b} {c} / {d})"),
            3=>format!("color(from {left} {sp} r g b / {d})"),
            4=>format!("color({sp} {a} {b} {c} / {d})"),
            5=>format!("light-dark({left}, {right})"),
            6=>format!("rgb(calc({a} + {b} * {c}) {d} 0 / 40%)"),
            7=>format!("color-mix(in {sp}{}, {left}{}, {right}{}, blue)",methods[next()%methods.len()],pct[next()%pct.len()],pct[next()%pct.len()]),
            8=>format!("color-mix(in {sp}, {left}{}, {right}{})",pct[next()%pct.len()],pct[next()%pct.len()]),
            _=>format!("{f}(from {left} 0.2 0.4 1)"),
        };
        if i%97==0 {s=format!("color-mix(in {sp}, {left},)")}
        if i%101==0 {s=format!("color-mix(in {sp},)")}
        if i%7==0{s=format!("contrast-color({s})")}
        CURRENT.with_borrow_mut(|v|v.clone_from(&s));
        fold_case(&s);
    }
    println!("{}",VISITS.get());
}
