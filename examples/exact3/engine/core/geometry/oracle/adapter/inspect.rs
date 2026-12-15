        let mut names=alloc::vec::Vec::new();
        let mut rows=alloc::vec::Vec::<u32>::new();
        let mut result=Self{text:kind.text,button:kind.button,..Default::default()};
        let initial=StyleRule::initial_content_box();
        if let StyleOperand::Implied(v)=initial.operand{
            result.apply(initial.property,v);
        }
        let k=kind.text as u32+2*kind.button as u32+4*kind.button_box as u32+8*kind.control as u32+
            16*kind.field as u32+32*kind.image as u32+64*kind.metadata as u32;
        for b in bindings {
            let (mut prop,mut value)=(0,0);
            if let Some((p,v))=b.style {
                prop=p.0 as u32;
                if let Some(v)=v{
                    result.apply(p,v);
                    value=match v{
                        V::Keyword(1)=>1,V::Keyword(2)=>2,V::Color(_)|V::ColorPair(_)=>3,_=>0,
                    };
                }
            }
            rows.extend([names.len() as u32,b.name.len() as u32,prop,value,
                b.computed.map_or(0,|v|1+v as u32),
                b.computed_block_offset as u32+2*b.written as u32+4*b.text as u32]);
            names.extend_from_slice(b.name.as_bytes());
        }
        let mut seen=alloc::vec![0;rows.len()/2];
        let mut out=alloc::vec![0;2+4*(rows.len()/6)];
        let end=core_k::core_binding_inspect(k,direct_child,&names,&rows,&mut seen,&mut out).unwrap() as usize;
        let flags=out[0];
        result.leaf=flags&1!=0;
        result.plain_text=flags&2!=0;
        result.captioned=flags&4!=0;
        result.computed_block_offset=flags&8!=0;
        result.computed_limit=flags&16!=0;
        result.computed_root_edge=flags&32!=0;
        result.aligned=flags&64!=0;
        result.directed=flags&128!=0;
        result.literal_colour=(out[1]!=0).then_some(out[1]==2);
        for &code in &out[2..end]{
            gap(match code{
                1=>"style-binding.duplicate-computed",
                2=>"layout.native-control-size",
                3=>"prop.text.non-text-node",
                4=>"prop.imageSource.non-image-node",
                5=>"layout.image-paint-order",
                _=>unreachable!(),
            }.into());
        }
