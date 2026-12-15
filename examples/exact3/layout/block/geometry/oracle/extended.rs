#[test]
fn lb_geometry_boundaries() {
    use crate::{geometry as g, logical as l};
    use WritingMode::*;
    let modes=[HorizontalTb, VerticalRl, VerticalLr, SidewaysRl, SidewaysLr];
    let mut seed=0xa1561f37_u32;
    let mut rand=||{
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        U::from_raw(seed as i32)
    };
    for mode in modes {
        for direction in [Direction::Ltr,Direction::Rtl] {
            let w=Writing{mode,direction};
            l::axis_side_indices(w);
            for m in modes {
                let other=Writing{mode:m,direction};
                l::is_orthogonal(w,other);
                for mask in 0..4 {
                    let basis=[(mask&1!=0).then(||rand()),(mask&2!=0).then(||rand())];
                    for a in [Available::Definite(rand()),Available::MaxContent,Available::MinContent] {
                        l::orthogonal_child_space(w,basis,[a,Available::MinContent],other,EnvRevision(0xf1234567aabbccdd));
                    }
                }
            }
            for x in [U::MIN,U::MAX,U::ZERO,U::from_raw(-1),rand(),rand()] {
                let y=rand();
                let size=LayoutSize{width:x,height:y};
                let child=LayoutSize{width:rand(),height:rand()};
                l::logical_size(w,size);
                l::physical_size(w,[x,y]);
                l::final_physical_size(w,x,y);
                l::physical_child_origin(w,size,child,y,x);
                l::physical_static_point(w,size,child,x,y);
                l::physical_axis_sides(w,LayoutSides{top:x,right:y,bottom:rand(),left:rand()});
                l::physical_shift_to_logical(w,LayoutPoint{x,y});
                let a=MarginStrut{positive:x,negative:y};
                g::sum(a);
                g::margin(a,rand());
                g::join(a,MarginStrut{positive:rand(),negative:rand()});
                g::translate(g::point(x,y),g::point(rand(),rand()));
            }
            for side in [FloatSide::None,FloatSide::Left,FloatSide::Right,FloatSide::InlineStart,FloatSide::InlineEnd] {
                g::left(side,direction);
            }
            for c in [ClearSide::None,ClearSide::Left,ClearSide::Right,ClearSide::Both,ClearSide::InlineStart,ClearSide::InlineEnd] {
                g::clears(c,true,direction);
                g::clears(c,false,direction);
            }
        }
    }
    for display in [Display::Inline,Display::None,Display::Block,Display::FlowRoot,Display::InlineBlock,
        Display::Flex,Display::InlineFlex,Display::Grid,Display::InlineGrid,Display::GridLanes,
        Display::InlineGridLanes,Display::Table,Display::TableRow,Display::TableCell,Display::Contents] {
        let base=BoxStyle{display,..Default::default()};
        g::solver(&base);
        for position in [Position::Static,Position::Relative,Position::Absolute,Position::Fixed,Position::Sticky] {
            let mut s=BoxStyle{position,..base.clone()};
            g::positioned(&s);
            g::separate(&s);
            g::is_inline(&s);
            s.clear=ClearSide::Left;
            g::is_inline(&s);
            s.float=FloatSide::Right;
            g::separate(&s);
            g::is_inline(&s);
        }
        let mut s=base.clone();
        s.align_content=AlignContent::Center;
        g::separate(&s);
        for x in [Overflow::Visible,Overflow::Clip,Overflow::Hidden,Overflow::Scroll,Overflow::Auto] {
            let mut s=base.clone();
            s.overflow[0]=x;
            g::separate(&s);
            s.overflow=[Overflow::Clip,x];
            g::separate(&s);
        }
        let mut s=base;
        s.column_style_mut().width=Some(U::from_raw(3));
        g::separate(&s);
        s.column_style_mut().count=core::num::NonZeroU16::new(2);
        s.column_style_mut().width=None;
        g::separate(&s);
        s.leaf_sizing=LeafSizing::Replaced{ratio_from_host:false};
        g::separate(&s);
    }
}
