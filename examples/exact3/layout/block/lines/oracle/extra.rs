#[test]
fn line_transfers(){
    for n in [0,1,255,256,257,512,513]{
        let mut p=Pending::default();
        for i in 0..n{
            let coord=point(U::from_raw(i),U::from_raw(-i));
            p.push(LineRecord{origin:coord,baseline:U::MAX,height:U::from_raw(3),
                glyphs:vec![LineGlyph{glyph:Glyph{id:1,cluster:0,advance:1.,x_offset:0.,y_offset:0.},source:0..1,face:0,position:coord}],
                text_ranges:vec![LineTextRange{character:'A',source:0..1,position:coord,width:U::ZERO};2],
                atomics:vec![LineAtomic{node:NodeKey{index:0,generation:0},source:0..1,bounds:LayoutRect{y:coord.y,..Default::default()}}],
                ..Default::default()});
        }
        let (mut i,mut j)=(0,0);
        while p.shift_one(&mut i,&mut j,U::MIN){}
        let arena=FragmentArena::default();
        let mut result=p.publish(&arena,&mut Budget::new(0));
        for _ in 0..24{
            if result.is_some(){break}
            result=p.publish(&arena,&mut Budget::new(1));
        }
        let id=result.unwrap();let lines=arena.lines(id);
        for (from,to,dy) in [(U::MIN,U::MAX,U::MAX),(U::MIN,U::MIN,U::ZERO),(Z,U::MAX,U::MIN)]{
            let _=cut_lines(&lines,from,to,dy);
        }
    }
}
