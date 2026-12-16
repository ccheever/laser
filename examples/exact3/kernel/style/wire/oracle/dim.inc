use crate::style::{IntrinsicSize,ViewportUnit,Region,SegmentVar};
        let [_,_,tag,a,b,c,_]=self.k_read(5,style,admits_auto)?;
        let word=k::ks_wire_dimension_model(tag as u32,a,b,c).unwrap();
        let kind=((word>>8)&255) as usize;
        let edge=(word>>16) as usize;
        let x=single(a);
        Ok(match word&255 {
            0=>Dimension::Auto,
            1=>Dimension::Intrinsic(IntrinsicSize::ALL[kind]),
            2=>Dimension::Points(x),
            3=>Dimension::Percent(x),
            4=>Dimension::Calc(x,single(b)),
            5=>Dimension::Env(Edge::ALL[edge],x),
            6=>Dimension::Region(Region::ALL[kind],Edge::ALL[edge],x),
            7=>Dimension::Segment(SegmentVar::ALL[kind],b as u8,c as u8,x),
            8=>Dimension::Viewport(ViewportUnit::ALL[kind],x),
            9=>Dimension::Compare(crate::style::Comparison::decode(self,style)?),
            _=>unreachable!()
        })
