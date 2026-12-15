for ascent in [-0.,0.,0.125,9.9,12345.5]{
 for gap in [-7.25f32,-0.,0.,1.,2.,5.5]{
 for line_height in [None,Some(LayoutUnit::ZERO),Some(unit(21.5,Rounding::Trunc))]{
  let m=FontMetrics{ascent,descent:3.1,line_gap:gap,x_height:0.,alphabetic_baseline:0.,ideographic_baseline:0.,hanging_baseline:0.};
  let s=TextStyle{line_height,..Default::default()};
  let a=te_libm_extents(m,&s);let b=extents(m,&s);
  let mut row=vec![0,ascent.to_bits(),m.descent.to_bits(),gap.to_bits(),line_height.is_some()as u32];
  for v in [line_height.unwrap_or_default().to_f64(),a.above,a.below,b.above,b.below]{row.extend([v.to_bits() as u32,(v.to_bits()>>32) as u32]);}
  emit(&row);
 }
 }
}
let p=Prepared::prepare(&Items::plain("a a a"),&[TextStyle::default()],Settings::default(),&mut DeterministicShaper::default(),None).unwrap();
let mut job=PaintJob::new(p.as_ref(),0,*p.breaks.last().unwrap(),LayoutUnit::ZERO,0.,500.);
for start in 0..=2 {
 for end in 2..=5 {
 for skip in 0..=5 {
 job.first=start; job.fit_end=end;job.skipped_space=skip;
 for i in 0..5{emit(&[1,start as u32,end as u32,skip as u32,i as u32,p.flow.cells[i].ch()as u32,job.justifiable_space(p.as_ref(),i)as u32]);}
 }
 }
}
