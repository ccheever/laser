use exact_game_tiles::*;
const WALL: Cell=Cell{tile:1,flags:SOLID};
fn packed(c: Cell)->i32 { c.tile as i32 | (c.flags as i32)<<16 }
fn bytes(s:&str)->String {
    format!("b\"{}\"",s.bytes().map(|b|format!("\\x{b:02x}")).collect::<String>())
}
pub fn vectors() {
    let source=std::fs::read_to_string("tiles/tests/common/level.txt").unwrap();
    let book=[('.',Cell::EMPTY),('#',WALL),('=',Cell{tile:2,flags:ONE_WAY}),('🪨',Cell{tile:65535,flags:15})];
    let duplicate=[('#',WALL),('#',Cell::EMPTY)];
    let bad=[('!',Cell{tile:0,flags:16})];
    let cases:&[(&str,_,&[(char,Cell)])]=&[
        ("..##\n#...",[-9,-1],&book[..2]),("?",[0,0],&book),("#\n##",[0,0],&book),
        ("#",[i32::MAX,0],&book),("\n",[0,i32::MAX],&book),("",[0,0],&duplicate),
        ("",[0,0],&bad),("",[0,0],&[('\r',WALL)]),("",[0,0],&[('\n',WALL)]),
        ("",[0,0],&book),("🪨.\r\n#=\r\n",[-2,7],&book),("#\r",[0,0],&book),
        ("#",[i32::MAX-1,i32::MAX-1],&book),("??\n#",[0,0],&book),
        ("#\n??",[0,0],&book),(&source,[0,0],&book[..3])];
    for (i,&(s,origin,legend)) in cases.iter().enumerate(){
        let mut result=Layer::from_text(origin,s,legend);
        let code=match &result {Ok(_)=>0,Err(TextError::Legend)=>1,Err(TextError::Ragged)=>2,Err(TextError::Unknown)=>3,Err(TextError::Extent)=>4};
        println!("pub fn test_text_{i}() -> bool:\n\tvar book: FixedArray[u32, {}]=fixed_new()",legend.len()*2);
        for (j,&(c,v)) in legend.iter().enumerate(){println!("\tbook[{}]={}\n\tbook[{}]={}",j*2,c as u32,j*2+1,packed(v));}
        let [x,y]=origin;
        let mut end=origin;
        let mut expected=String::new();
        let mut chunks=0;
        if let Ok(ref mut layer)=result {
            end[0]+=s.lines().next().unwrap_or("").chars().count() as i32;
            end[1]+=s.lines().count() as i32;
            expected=layer.to_text(Rect{min:origin,max:end},legend).unwrap();
            chunks=layer.chunks();
        }
        println!("\treturn gt_replay_text(text: {},book: book.as_slice(),x: {x},y: {y},right: {},top: {},code: {code},chunks: {chunks},expected: {})",bytes(s),end[0],end[1],bytes(&expected));
    }
    let mut layer=Layer::default();
    let mut seed=98311u32;
    println!("pub fn test_edits() -> bool:\n\tvar store: FixedArray[i32,4092]=fixed_new()\n\tvar used: u32=0");
    for i in 0..44 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let [x,y]=match i {0|1|2=>[-1,-1],3=>[i32::MIN,i32::MAX],4=>[32768,0],5=>[-32769,5],6=>[4000000,-4000000],_=>[(seed%38) as i32-19,((seed>>8)%38) as i32-19]};
        let v=match i{0|1=>WALL,2=>Cell::EMPTY,_=>Cell{tile:seed as u16,flags:(seed>>20) as u8&15}};
        layer.set([x,y],v);
        println!("\tif not gt_replay_edit(edit store:,edit used:,x: {x},y: {y},value: {},count: {},solid: {},platform: {}): return false",packed(layer.get([x,y])),layer.chunks(),layer.solid_at([x,y]),layer.platform_at([x,y]));
    }
    println!("\treturn true");
}
