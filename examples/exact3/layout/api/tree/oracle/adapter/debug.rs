        fn style_fields(out:&mut String,tag:u32,image:&[u64],count:u32,value:impl Fn(u32)->String){
            let mut cursor=[0;2];
            let mut buf=[0;768];
            while cursor[0]<count {
                let field=cursor[0];
                assert!(tree_k::la_tree_style_field(tag,&mut cursor,image,&[],&mut buf).unwrap());
                if cursor[1]!=0 {
                    out.push_str(core::str::from_utf8(&buf[..cursor[1] as usize]).unwrap());
                }else{
                    // The callback requested this one nested value. K
                    // supplies the declaration name and all delimiters.
                    assert_eq!(cursor[0],field);
                    let context:Vec<u64>=value(field).bytes().map(u64::from).collect();
                    let mut large=vec![0;768+context.len()];
                    assert!(tree_k::la_tree_style_field(tag,&mut cursor,image,&context,&mut large).unwrap());
                    out.push_str(core::str::from_utf8(&large[..cursor[1] as usize]).unwrap());
                }
                assert_eq!(cursor[0],field+1);
            }
        }
        fn lengths(image:&mut [u64],start:usize,values:&[LengthValue]){
            for (dst,v) in image[start..].chunks_exact_mut(5).zip(values) {
                let (tag,word)=match *v {
                    LengthValue::Auto=>(0,0),LengthValue::Px(n)=>(1,n.to_bits()),
                    LengthValue::Percent(n)=>(2,n.to_bits()),LengthValue::AuthoredPercent(p)=>{
                        let bits=p.coefficient() as u64;
                        dst[2]=bits&0xffffffff;
                        dst[3]=bits>>32;
                        dst[4]=p.exponent as u32 as u64;
                        (3,0)
                    },
                    LengthValue::Calc(id)=>(4,id.0),LengthValue::Keyword(k)=>(5,k as u32)
                };
                dst[0]=tag;
                dst[1]=word.into();
            }
        }
        fn box_debug(out:&mut String,b:&BoxStyle){
            let mut a=[0u64;205];
            a[0]=b.position as u64;
            a[1]=b.box_sizing as u64;
            lengths(&mut a,2,&b.size);
            lengths(&mut a,12,&b.max_size);
            lengths(&mut a,22,&b.margin);
            lengths(&mut a,42,&b.padding);
            lengths(&mut a,66,&b.inset);
            lengths(&mut a,94,&b.min_size);
            lengths(&mut a,117,&[b.flex_basis]);
            lengths(&mut a,129,&b.gap);
            for (at,s) in [(62,b.border),(109,b.scrollbar_gutter),(192,b.absolute_clearance)]{
                for (i,u) in [s.top,s.right,s.bottom,s.left].into_iter().enumerate(){a[at+i]=u.raw() as u32 as u64}
            }
            a[86]=b.display as u64;
            a[87]=b.writing.mode as u64;
            a[88]=b.writing.direction as u64;
            a[89]=u64::from(!matches!(b.leaf_sizing,crate::LeafSizing::Intrinsic));
            a[93]=b.hypothetical_inline.into();
            for (i,&v) in b.trimmed_margins.iter().enumerate(){a[104]|=u64::from(v)<<i}
            a[105]=b.float as u64;
            a[106]=b.clear as u64;
            a[107]=b.overflow[0] as u64;
            a[108]=b.overflow[1] as u64;
            a[113]=b.flex_direction as u64;
            a[114]=b.flex_wrap as u64;
            a[115]=b.flex_grow.to_bits().into();
            a[116]=b.flex_shrink.to_bits().into();
            a[122]=b.flex_outset.is_some().into();
            a[124]=b.flex_item_keywords.0.into();
            a[125]=b.justify_content as u64;
            a[126]=b.align_items as u64;
            a[127]=b.align_self as u64;
            a[128]=b.align_content as u64;
            a[139]=b.columns.is_some().into();
            a[141]=b.order as u32 as u64;
            a[142]=b.aspect_ratio.is_some().into();
            a[145]=b.aspect_ratio_content_box.into();
            a[196]=b.inset_credit.into();
            let d=b.resolved_deps;
            a[197..].copy_from_slice(&[d.percentage[0],d.percentage[1],d.calc[0],d.calc[1],
                d.available_block,d.viewport,d.clearance,d.nan_lengths]);
            style_fields(out,14,&a,40,|field|match field{
                3=>format!("{:?}",b.leaf_sizing),6=>format!("{:?}",b.size),7=>format!("{:?}",b.min_size),
                8=>format!("{:?}",b.max_size),9=>format!("{:?}",b.margin),11=>format!("{:?}",b.padding),
                13=>format!("{:?}",b.inset),20=>format!("{:?}",b.flex_grow),21=>format!("{:?}",b.flex_shrink),
                22=>format!("{:?}",b.flex_basis),23=>format!("{:?}",b.flex_outset),29=>format!("{:?}",b.gap),
                30=>format!("{:?}",b.columns),32=>format!("{:?}",b.aspect_ratio),34=>format!("{:?}",b.grid),
                35=>format!("{:?}",b.grid_container),36=>format!("{:?}",b.grid_item),_=>unreachable!()
            });
        }
        fn text_debug(out:&mut String,t:&TextStyle){
            let vertical=match t.vertical_align {
                VerticalAlign::Baseline=>0,VerticalAlign::Sub=>1,VerticalAlign::Super=>2,VerticalAlign::Top=>3,
                VerticalAlign::TextTop=>4,VerticalAlign::Middle=>5,VerticalAlign::Bottom=>6,
                VerticalAlign::TextBottom=>7,VerticalAlign::Length(_)=>8,
            };
            let f=&t.font;
            let a=[u64::from(f.font.0),f.font.size().to_bits().into(),f.size.to_bits().into(),f.weight.into(),
                f.features.0.into(),t.lang.0.into(),t.white_space as u64,t.line_break as u64,t.word_break as u64,
                t.overflow_wrap as u64,t.text_wrap as u64,t.text_align as u64,vertical,0,0,0,0,0,t.unicode_bidi as u64,
                t.letter_spacing.raw() as u32 as u64,t.word_spacing.raw() as u32 as u64,t.line_height.is_some().into(),
                t.line_height.map_or(0,|v|v.raw() as u32 as u64),t.properties.is_some().into(),0,
                t.orphans.0.get().into(),t.widows.0.get().into()];
            style_fields(out,15,&a,16,|field|match field{
                0=>format!("{:?}",t.font),8=>format!("{:?}",t.vertical_align),
                13=>format!("{:?}",t.properties),_=>unreachable!()
            });
        }
