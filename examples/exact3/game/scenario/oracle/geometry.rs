
#[test]
fn geometry_vectors() {
    for fixture in 0..5 {
        for flags in 0..8u32 {
            let (producer,rects):(fn()->Renderer,Vec<f32>)=match fixture {
                0|3|4=>(renderer,vec![20.,20.,60.,60.]),
                1=>(two_marks_renderer,vec![20.,20.,40.,40.,40.,20.,120.,40.]),
                _=>(rounded_marks_renderer,vec![0.,0.,1.75,1.5]),
            };
            let (width,pixels,scale)=if fixture==2 {(1.,2u32,1.5f32)}else{(100.,100,1.)};
            let insets=if fixture==3 {[20.5;4]}else if fixture==4 {[f32::from_bits(20.5f32.to_bits()-1);4]}else if fixture==2 {[0.;4]}else{[30.,10.,10.,30.]};
            let view=ViewStart::new(3,width,width,scale).safe_area(insets[0],insets[1],insets[2],insets[3]);
            let mut look=exact_game_scenario::Look::entity(entity(),3);
            if flags&1!=0 {look=look.inside_view();}
            if flags&2!=0 {look=look.inside_safe_area();}
            if flags&4!=0 {look=look.at_least(40.,40.);}
            let r=Scenario::new("placed bounds",Start::new(&Args::default(),7,Identity::default()).view(view))
                .renderer(producer).expect(Expect::Look(look)).run::<TestGame>();
            let mut row=vec![r.lines[0].status as u8];
            for n in [pixels,pixels,scale.to_bits()].into_iter().chain(insets.map(f32::to_bits))
                .chain([40f32.to_bits(),40f32.to_bits(),flags]).chain(rects.into_iter().map(f32::to_bits)) {
                row.extend(n.to_le_bytes());
            }
            record_vector("geometry",&row);
        }
    }
}
