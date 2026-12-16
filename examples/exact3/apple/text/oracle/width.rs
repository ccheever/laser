// This main replaces the million-case loop in the paired example.
// Observe what crossed the real C callback, including the width.
fn main() {
    let mode=std::env::args().nth(1).unwrap();
    let stock=PlatformStyledMeasure(record);
    let adapted=Candidate(record);
    let mut checked=0;
    let mut lost=0;
    for width in [AxisOffer::Definite(13.25), AxisOffer::Definite(-0.),
                  AxisOffer::MinContent, AxisOffer::MaxContent] {
        let style=TextStyle::initial();
        let runs=[TextRun::new("width",style)];
        let r=Measurement{runs:&runs,paragraph:Paragraph::initial(style),width,
            height:AxisOffer::MaxContent,exclusions:&[],atoms:Default::default()};
        let observe=|p:&dyn StyledPlatform|{
            let m=p.measure(&r);
            let row=RESULT.with(|v|v.take().unwrap());
            assert_eq!(row.3,m.width.to_bits());
            row
        };
        let mut expected=observe(&stock);
        let original=expected.3;
        if mode!="stock" {expected.3^=1;}
        let actual=observe(&adapted);
        if actual.3!=expected.3 {
            assert_eq!(actual.3,original);
            lost+=1;
            expected.3=original;
        }
        assert_eq!(actual,expected);
        checked+=1;
    }
    println!("{checked} {lost}");
    if lost!=0 {std::process::exit(17);}
}
