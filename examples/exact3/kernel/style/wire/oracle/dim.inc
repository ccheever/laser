use crate::style::{IntrinsicSize,ViewportUnit,Region,SegmentVar};
        let [_,_,kind,a,b,c,_]=self.k_read(5,style,admits_auto)?;
        let x=single(a);
        Ok(match kind{
            0=>Dimension::Auto,1=>Dimension::Points(x),2=>Dimension::Percent(x),
            3..=6=>Dimension::Env(Edge::ALL[kind as usize-3],x),
            7=>Dimension::Calc(x,single(b)),
            8..=13=>Dimension::Segment(SegmentVar::ALL[kind as usize-8],b as u8,c as u8,x),
            14..=23=>Dimension::Viewport(ViewportUnit::ALL[kind as usize-14],x),
            24=>Dimension::Compare(crate::style::Comparison::decode(self,style)?),
            25=>Dimension::Region(Region::ALL[b as usize],Edge::ALL[c as usize],x),
            26..=28=>Dimension::Intrinsic(IntrinsicSize::ALL[kind as usize-26]),
            _=>unreachable!()
        })
