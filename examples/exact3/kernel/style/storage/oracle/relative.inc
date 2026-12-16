fn storage_relative(dst:&mut crate::style::relative::Relative, src:&crate::style::relative::Relative, mask:StyleMask) {
    use crate::style::relative::{Relative,Unit};
    let mut loans=Vec::new();
    let mut pack=|source:&Relative| source.iter().map(|(id,unit,value)|{
        let (kind,mut argument)=crate::ln::components(&unit);
        if matches!(unit,Unit::FontMath(_)) {
            argument=u32::try_from(loans.len()).expect("at most two loans per StyleId");
            loans.push(unit);
        }
        laser_style::KsRelativeEntry{row:id.bit(),unit:kind,argument,valueBits:value.to_bits()}
    }).collect::<Vec<_>>();
    let old=pack(dst);
    let source=pack(src);
    let mut rows=[laser_style::KsRelativeEntry::default();256];
    let span=laser_style::ks_storage_relative(&old,&source,&mask.words,&mut rows).unwrap();
    assert_eq!(span.first,0);
    let mut next=Relative::default();
    for row in &rows[..span.count as usize] {
        let unit=if row.unit==7 {loans[row.argument as usize].clone()}
                 else {crate::ln::unit(row.unit,row.argument)};
        next.put(StyleId::from_bit(row.row).unwrap(),Some((unit,f32::from_bits(row.valueBits))));
    }
    *dst=next;
}
