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
        let pads=[self.padding_top.spaced(env,down),self.padding_right.spaced(env,across),
                  self.padding_bottom.spaced(env,down),self.padding_left.spaced(env,across)];
        let mut borders=None;
        let mut step=laser_style::ks_rows_box(0,false).unwrap();
        loop {
            let (tag,bits)=match step{
                0=>return false,
                1=>return true,
                2..=5=>{
                    let (tag,[a,_,_,_],_)=crate::row_json::dim(&pads[(step-2) as usize].resolve(env));
                    (tag,a as u32)
                }
                6..=9=>(29,borders.get_or_insert_with(||self.border_widths())[(step-6) as usize].to_bits()),
                _=>unreachable!()
            };
            step=laser_style::ks_rows_box(step,laser_style::ks_rows_padding(tag,bits).unwrap()).unwrap();
        }''')
    s=body(s,'has_undefined_segment','self.k_segments(env,None)')
    s=body(s,'with_initial_segments','''let mut out=self.clone();
        self.k_segments(env,Some(&mut out));
        out''')
    s=body(s,'parse_calc','Self::k_parse(text,false)')
    s=body(s,'parse_env','Self::k_parse(text,true)')
    s=body(s,'unsets','''if laser_style::ks_rows_choice(2,k_value(self).0).unwrap()==0{return false}
        Self::text_unsets(self.text(style).unwrap(),style)''')
    s=body(s,'auto_i32','''match laser_style::ks_rows_choice(0,k_value(self).0).unwrap(){
            0=>Ok(None),
            1=>match laser_style::ks_rows_auto(self.text(style)?.as_bytes()).unwrap(){
                u64::MAX=>Err(StyleValueError::WrongKind{style,expected:"integer or auto"}),
                4294967296=>Ok(None),n=>Ok(Some(n as i32))
            },
            2=>self.int(style,i32::MIN as f64,i32::MAX as f64).map(|n|Some(n as i32)),
            _=>unreachable!()
        }''')
    s=body(s,'color_value','''if laser_style::ks_rows_choice(1,k_value(self).0).unwrap()==1{
            if let Some(pair)=ColorValue::parse_light_dark(self.text(style)?){return Ok(pair)}
        }
        self.color(style).map(ColorValue::from)''')
    s=body(s,'default','ColorValue::from(Color::TRANSPARENT)',start='impl Default for ColorValue')
    s=body(s,'from','''let p=laser_style::ks_rows_fixed(c.0).unwrap();
        ColorValue::Fixed(Color(p.bits as u32))''',start='impl From<Color>')
    s=s.replace("pub const fn name(self)", "pub fn name(self)")
    s=body(s,'name','''let mut dst=[0;16];
        let n=laser_style::ks_rows_css(26+self as u32,0,0,0,&mut dst).unwrap();
        match &dst[..n as usize]{
            b"min-content"=>"min-content",b"max-content"=>"max-content",b"fit-content"=>"fit-content",_=>unreachable!()
        }''',start='impl IntrinsicSize')
    import re
    limit=re.search('KS_ROWS_GRID_LIMIT: u32=([0-9]+)',(here.parent/'dispatch.lsrk').read_text())[1]
    s=s.replace('MAX_GRID_TRACKS: usize = 10_000;',f'MAX_GRID_TRACKS: usize = {limit};')
    return s+'\n'+(here/'values.inc').read_text()+'\n'+(here/'dispatch.inc').read_text()
