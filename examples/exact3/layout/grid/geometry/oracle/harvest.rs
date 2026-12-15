// Appended to a scratch copy of the grid crate root for private item access.
// The modules under test come byte for byte from the Rust pin.
fn directions() -> impl Iterator<Item = Writing> {
    use WritingMode::*;
    [HorizontalTb, VerticalRl, VerticalLr, SidewaysRl, SidewaysLr]
        .into_iter()
        .flat_map(|mode| [Direction::Ltr, Direction::Rtl].map(|direction| Writing { mode, direction }))
}

fn style_cases() {
    {
        use AlignItems::*;
        for v in [Normal, Stretch, Start, End, FlexStart, FlexEnd, Center, Baseline, LastBaseline] {
            println!("as_self\t{}\t{}", v as u32, as_self(v) as u32);
        }
    }
    {
        use JustifyContent::*;
        for v in [Normal, FlexStart, FlexEnd, Start, End, Center, SpaceBetween, SpaceAround, SpaceEvenly, Stretch] {
            println!("justify_content\t{}\t{}", v as u32, ContentAlign::from(v) as u32);
        }
    }
    {
        use AlignContent::*;
        for v in [Normal, Stretch, Start, End, FlexStart, FlexEnd, Center, SpaceBetween, SpaceAround, SpaceEvenly, Baseline, LastBaseline] {
            println!("align_content\t{}\t{}", v as u32, ContentAlign::from(v) as u32);
        }
    }
    use AlignSelf::*;
    use GridAlignment::*;
    let choices = [Auto, Normal, Stretch, Start, End, FlexStart, FlexEnd, Center, Baseline, LastBaseline];
    let mut cases = vec![];
    for value in choices {
        cases.push((0, value, false, Standard(value)));
        cases.push((1, value, false, Safe(value)));
    }
    for safe in [false, true] {
        cases.push((2, Auto, safe, SelfStart { safe }));
        cases.push((3, Auto, safe, SelfEnd { safe }));
        cases.push((4, Auto, safe, Left { safe }));
        cases.push((5, Auto, safe, Right { safe }));
    }
    for (tag, own, safe, alignment) in cases {
        for fallback in choices {
            if alignment != Standard(Auto) && fallback != Center { continue; }
            for axis in 0..2 {
                print!("alignment\t{tag}\t{}\t{}\t{}\t{axis}\t", own as u32, safe as u8, fallback as u32);
                for parent in directions() {
                    for child in directions() {
                        let (resolved, safe) = resolve_alignment(alignment, fallback, axis, parent, child);
                        print!("{:02x}", resolved as u8 + ((safe as u8) << 4));
                    }
                }
                println!();
            }
        }
    }
}

fn main() {
    style_cases();
}
