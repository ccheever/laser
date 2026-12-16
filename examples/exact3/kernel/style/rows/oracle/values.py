from pathlib import Path
here=Path(__file__).parent

def apply(s,body):
    for name in ('f32','css_text','text','vec2','dimension','resolve','undefined_segment'):
        at=s.index('fn '+name+'(')
        first=s.rindex('\n',0,at)
        end=s.index('\n    }',at)+6
        s=s[:first]+s[end:]
    # Remove documentation attached to replaced methods in this copy.
    s=s.replace('    #[doc(hidden)]\n\n    /// Whether a padding','    /// Whether a padding')
    s=body(s,'unpadded','''let (down,across)=(cells::ROW,cells::COLUMN);
        [self.padding_top.spaced(env,down),self.padding_right.spaced(env,across),
         self.padding_bottom.spaced(env,down),self.padding_left.spaced(env,across)]
        .iter().all(|d|{
            let (tag,[a,_,_,_],_)=crate::row_json::dim(&d.resolve(env));
            laser_style::ks_rows_padding(tag,a as u32).unwrap()
        }) && self.border_widths().into_iter().all(|w|laser_style::ks_rows_padding(29,w.to_bits()).unwrap())''')
    s=body(s,'has_undefined_segment','''let mut ids=[0;256];
        let count=laser_style::ks_rows_ids(&self.mask.words,&mut ids).unwrap();
        ids[..count as usize].iter().any(|id|matches!(self.get(StyleId::ALL[*id as usize]),RowValue::Dimension(d) if d.undefined_segment(env)))''')
    s=body(s,'with_initial_segments','''let mut out=self.clone();
        let defaults=StyleProps::default();
        let mut ids=[0;256];
        let count=laser_style::ks_rows_ids(&self.mask.words,&mut ids).unwrap();
        for index in &ids[..count as usize]{
            let id=StyleId::ALL[*index as usize];
            if let RowValue::Dimension(d)=self.get(id){
                if d.undefined_segment(env){
                    if let RowValue::Dimension(initial)=defaults.get(id){
                        let (tag,[a,_,_,_],_)=crate::row_json::dim(&initial);
                        let v=laser_style::ks_rows_initial(tag,a as u32).unwrap();
                        let value=match v.tag{
                            0=>StyleValue::Number(f64::from_bits(v.bits)),2=>StyleValue::Percent(f64::from_bits(v.bits)),
                            3=>StyleValue::Auto,_=>unreachable!()
                        };
                        let _=out.set_dynamic(id,&value);
                    }
                }
            }
        }
        out''')
    return s+'\n'+(here/'values.inc').read_text()
