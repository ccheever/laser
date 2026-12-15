include!("modules.rs");

fn blend(b: u32) -> Blend {
    [Blend::Opaque, Blend::Alpha, Blend::Add][b as usize]
}

fn random(state: &mut u32) -> u32 {
    *state = state.wrapping_mul(1664525).wrapping_add(1013904223);
    *state
}

fn row(label: &str, words: &[u32]) {
    print!("{label}");
    for word in words { print!(" {word}"); }
    println!();
}

fn halves(x:u64) -> [u32;2] { [x as u32, (x>>32) as u32] }

fn order_case(b:u32, l:i16, mode:u32, w:u32, next:u32) {
    let order = if mode==0 { Order::Y } else { Order::Key(w as i32) };
    let packed=std::panic::catch_unwind(||sort::pack(blend(b),l,order,f32::from_bits(w)));
    let key=packed.unwrap_or(u64::MAX);
    let decoded=match sort::decode_order(key) {
        Order::Y => 0, Order::Key(k)=> (1u64<<32)|k as u32 as u64
    };
    let moved=std::panic::catch_unwind(||sort::rekey_y(key,f32::from_bits(next))).unwrap_or(u64::MAX);
    let band=[sort::OPAQUE_KEYS,sort::ALPHA_KEYS,sort::ADD_KEYS][b as usize].clone();
    let mut words=vec![b,l as u16 as u32,mode,w,next];
    for x in [key,decoded,moved,band.start,band.end] {words.extend(halves(x));}
    row("sort",&words);
}

#[cfg(not(benchmark))]
fn main(){
    std::panic::set_hook(Box::new(|_|{}));
    let mut seed=2031; encodings(&mut seed); fonts(&mut seed);
    for i in 0..2 {
        let (key,y)=fixture(i);
        order_case(0,0,0,y.to_bits(),0);
        order_case(0,0,1,key as u32,y.to_bits());
    }
    for w in fixture_keys().into_iter().chain([0,1,0x80000000,0x80000001,0x7f7fffff,0xff7fffff,0x7f800000,0xff800000,0x7fc00001,u32::MAX]) {
        for mode in 0..2 { for layer in [i16::MIN,-1,0,i16::MAX] {
            order_case(mode+1,layer,mode,w,w);
        }}
    }
    for i in 0..128 {
        order_case(i%3,random(&mut seed) as i16,i%2,random(&mut seed),random(&mut seed));
    }
}
#[cfg(benchmark)]
include!("bench.rs");

fn encodings(seed:&mut u32) {
    let mut quad:Vec<_>=QUAD.into_iter().flatten().map(f32::to_bits).collect();
    quad.push(PAYLOAD as u32);
    row("quad",&quad);
    for (i,(name,builder)) in Sprites::KINDS.iter().enumerate(){
        for (b,text) in [name,builder].into_iter().enumerate(){
            let mut v=vec![i as u32,b as u32];
            v.extend(text.bytes().map(u32::from));
            v.push(0);
            row("kind",&v);
        }
    }
    for i in 0..48 {
        let rect=[i,7,2,4];
        let dims=[if i==47{u32::MAX}else{51},13];
        let flip=[i&1!=0,i&2!=0];
        let mut words=rect.to_vec();
        words.extend(dims);
        words.push(i&3);
        words.extend(uv(rect,dims,flip).map(f32::to_bits));
        let b=i%3;
        let l=random(seed) as i16;
        let o=if i%2==1{Order::Y}else{Order::Key(i as i32)};
        let g=random(seed) as u8;
        words.extend([i,b,i%2,g as u32,l as u16 as u32,pack_word1(i,blend(b),o,g,l)]);
        let alpha=[0,254,255,128][i as usize%4];
        let rejected=std::panic::catch_unwind(||opaque_alpha("Sprite tint",blend(b),alpha)).is_err();
        words.extend([alpha as u32,if rejected{204}else{0}]);
        let mut a:[u32;12]=std::array::from_fn(|_|random(seed));
        a[1]=0xffc12345;
        a[3]=0x80000000;
        words.extend(a);
        let f=a.map(f32::from_bits);
        let data=encode_payload(f[..4].try_into().unwrap(),f[4..8].try_into().unwrap(),f[8..10].try_into().unwrap(),a[10],a[11]);
        words.extend(data.chunks_exact(4).map(|b|u32::from_le_bytes(b.try_into().unwrap())));
        row("encode",&words);
    }
}

fn fonts(seed:&mut u32){
    let mut metrics=vec![GLYPH_SIZE[0],GLYPH_SIZE[1],FONT_ATLAS_SIZE[0],font::ASCII_ATLAS_SIZE[0],font::LINE_HEIGHT.to_bits(),font::BASELINE.to_bits(),font::ascii_set().replacement as u32];
    for i in 0..=14 {metrics.push(font::glyph_char(i).map_or(0,|c|c as u32));}
    row("metrics",&metrics);
    for code in (30..=128).chain([0,233,0x1f680,0x10ffff]){
        let ch=char::from_u32(code).unwrap();
        let mut words=vec![code];
        for bitmap in [exact_game_2d::builtin_glyph_bitmap(ch),exact_game_2d::glyph_bitmap(ch)]{
            words.extend(halves(bitmap.map_or(u64::MAX,|a|a.into_iter().rev().fold(0,|n,b|(n<<8)|b as u64))));
        }
        if let Some(g)=exact_game_2d::builtin_glyph(ch){
            words.push(code);
            words.extend(g.cell);
            words.extend([g.advance.to_bits(),g.offset.x.to_bits(),g.offset.y.to_bits()]);
        }
        row("bitmap",&words);
    }
    for (i,bytes) in [font::ascii_atlas_rgba(),font::font_atlas_rgba()].into_iter().enumerate(){
        let mut words=vec![i as u32];
        words.extend(bytes.chunks_exact(4).map(|b|u32::from_le_bytes(b.try_into().unwrap())));
        row("raster",&words);
    }
    for i in 0..14 { formatted(sample(i).1,false); }
    for value in [0,-1,59,60,61,i64::MIN,i64::MAX] {
        for flags in 0..8 {
            formatted(Number::new(value,8.,[255;4]).zero_pad(flags&1!=0).percent(flags&2!=0).minutes_seconds(flags&4!=0).digits(7).decimals(flags%3),false);
        }
    }
    for ignore in [false,true] {
        formatted(Number::new(-1,8.,[255;4]).digits(255).zero_pad(true).percent(true).minutes_seconds(true).decimals(255),ignore);
    }
    for _ in 0..12 {
        let mut f=|| (random(seed) as i32 as f32)/33554432.;
        let (scale,base,x,y,dx,dy)=(f(),f(),f(),f(),f(),f());
        let glyph=Glyph::new('A',[0,1,5,7],6.,Vec2::new(dx,dy));
        let at=font::place_glyph(scale,base,Vec2::new(x,y),&glyph);
        row("place",&[scale,base,x,y,dx,dy,at.x,at.y].map(f32::to_bits));
    }
}

fn formatted(n:Number,ignore:bool){
    let mut v=halves(n.value as u64).to_vec();
    v.extend([n.digits as u32,n.decimals as u32,n.zero_pad as u32,n.percent as u32,n.minutes_seconds as u32,ignore as u32]);
    for (g,col) in font::format_number(&n,ignore) {
        assert_eq!(col as usize,v.len()-8);
        v.push(g as u32);
    }
    row("format",&v);
}
