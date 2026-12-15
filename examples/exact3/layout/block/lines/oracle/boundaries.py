"""Exercise the stock numerical blocks without a specific tree or shaper."""
def edges(stock):
    def block(start,stop):
        i=stock.index(start)
        return stock[i:stock.index(stop,i)]
    static=block("let top = self.offset.y + self.line.block;\n        if ctx","\n    }")
    static=static.replace("ctx.tree.style(node).hypothetical_inline","inline").replace("f.metrics.inner(0)","inner").replace("f.metrics.start.x","start_x")
    for rule in ["InlineStaticPosition","BoxBeforeBlockPlace","BlockStaticPositionOnLine"]:
        static=static.replace("f.applies(BlockRule::"+rule+")","enabled")
    piece=block("if !piece.edges[0]","let index = indices.entry")
    piece=piece.replace("piece.extent_of.and_then(|n| fragments.get(&n))","piece.extent_of.and_then(|_|fragment.as_ref())")
    piece=piece.replace("let m = sides(style.margin, f.metrics.inner(0), calc)?;","let m = margin;")
    piece=piece.replace("let size = ctx.arena.with(id, |f| f.size);","let size=id;atomic_source(&mut input,m,size);")
    overflow=block("let top = self.offset.y + self.line.block;\n        let extent","if f.scroll_content().is_none()")
    overflow=overflow.replace("f.metrics.padding.bottom","bottom").replace("f\n            .scroll_content()\n            .is_some()","scroll")
    return """
impl LineOutput{
    fn lb_edges(&mut self){
        let raw=U::from_raw;
        let node=NodeKey{index:7,generation:1};
        self.direction=Direction::Rtl;
        let start_x=raw(17);
        for direction in [Direction::Rtl,Direction::Ltr]{
            let writing=Writing{direction,..Writing::default()};
            for level in [None,Some(0),Some(1),Some(256),Some(257)]{
                self.out_of_flow.clear();
                if let Some(n)=level{self.out_of_flow.insert(node,n);}
                for inline in [false,true]{
                    for enabled in [false,true]{
                        for inner in [Some(raw(64)),None]{
                            for at in [point(raw(3),Z),point(raw(224),Z)]{
                                let input=form(&[1,w(self.offset.x),w(self.offset.y),w(self.line.block),w(self.line.origin),w(self.line.used),w(self.line.height),
                                    w(at.x),writing.direction as u32,self.direction as u32,inline as u32,enabled as u32,enabled as u32,enabled as u32,
                                    level.is_some() as u32,level.unwrap_or(0),w(start_x),inner.is_some() as u32,w(inner.unwrap_or(Z))]);
                                let (p,result)=(||{""" + static + """})();
                                trace(input,&[w(p.x),w(p.y),result.direction as u32]);
                            }
                        }
                    }
                }
            }
        }
        let bottom=raw(28);
        for scroll in [false,true]{
            for e in [[raw(200),raw(-99)],[raw(-1),raw(-2)],[raw(499),raw(499)],[raw(498),raw(497)]]{
                self.block_extent=e;
                """ + overflow + """
                trace(form(&[9,w(self.offset.y),w(self.line.block),w(self.line.height),w(e[0]),w(e[1]),
                    w(left),w(right),scroll as u32,w(bottom)]),&[w(left),w(start),w(right-left),w(end-start),scroll as u32]);
            }
        }
        let extent=[raw(-7),raw(43)];
        let shift=point(raw(-3),raw(9));
        let margin=LayoutSides{top:raw(7),left:raw(4),right:raw(9),bottom:raw(5)};
        for empty in [true,false]{
            self.line.empty_inline_line=empty;
            for extent_of in [Some(node),None]{
                for atomic in [Some([raw(8),raw(76)]),None]{
                    for fragment in [None,Some(LayoutSize{width:raw(13),height:raw(31)})]{
                        for edges in [[true,false],[false,true],[true,true]]{
                            for hanging in [None,Some([raw(9),raw(17)]),Some([raw(10),raw(22)]),Some([raw(17),raw(23)])]{
                                self.line.hanging=hanging;
                                let piece=&PlacedInline{node,style:0,inline:raw(10),width:raw(12),baseline:raw(8),edges,extent_of,atomic};
                                let mut padding=margin;
                                let mut border=LayoutSides{left:raw(5),right:raw(2),top:raw(3),bottom:raw(1)};
                                let mut input=piece_input(self,piece,extent,shift,padding,border);
                                """ + piece + """
                                piece_result(input,offset,size,padding,border,overflow);
                            }
                        }
                    }
                }
            }
        }
    }
}
fn line_boundaries(){
    let raw=U::from_raw;
    let line=Line{bytes:0..1,source:0..1,block:raw(5),origin:raw(3),height:raw(18),baseline:raw(8),used:raw(24),
        available:raw(34),scrollable_width:raw(24),selection_extension:None,discretionary:None,forced:false,
        empty_inline_line:false,hanging:None,shifted_baselines:false,glyphs:vec![],text_ranges:vec![],atomics:vec![],
        pieces:vec![],shape_failure:None};
    LineOutput{ranges:vec![],block_extent:[U::MAX,U::MIN],inline_extent:[raw(5),raw(29)],font_edges:None,cells:[usize::MAX;2],
        cell_extent_cache:None,out_of_flow:HashMap::new(),boxed:false,placeholders:false,direction:Direction::Ltr,places_read:false,
        places:vec![],line,offset:point(raw(2),raw(3)),glyph:0,atomic:0,piece:0}.lb_edges();
}
"""
