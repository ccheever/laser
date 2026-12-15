// The same public consumer runs once against each crate.
use exact_js_intl_catalogue::*;
fn main() {
    let raw=std::fs::read(std::env::var("INTL_ASSET").unwrap()).unwrap();
    let mut c=IntlCatalogue::from_postcard(&raw).unwrap();
    println!("{} {}",c.provider().marker_count(),c.provider().unique_payload_count());
    for tag in ["en-US","pt-PT","de-DE","es","ar-u-nu-arab","hi-IN-u-nu-deva","tr","ru","zh-TW","fr","pl","ja-JP"] {
        for style in [NumberStyle::Decimal,NumberStyle::Percent] {
            for x in [0.5,1234567.8912,-0.005,-12.345,f64::NAN,f64::NEG_INFINITY] {
                println!("number {tag} {x} {:?}",c.format_number(tag,&NumberOptions{style:style.clone(),..Default::default()},x).unwrap());
            }
        }
        for kind in [PluralKind::Cardinal,PluralKind::Ordinal] {
            for x in [1.,0.,2.,3.,11.,101.,-2.4,f64::NAN] {
                println!("plural {tag} {kind:?} {x} {}",c.select_plural(tag,kind,x).unwrap());
            }
        }
        for kind in [ListKind::Conjunction,ListKind::Disjunction,ListKind::Unit] {
            for width in [ListWidth::Long,ListWidth::Short,ListWidth::Narrow] {
                for items in [&["x","isla"][..],&["y","z","oso"]] {
                    println!("list {tag} {kind:?} {width:?} {:?}", c.format_list(tag,kind,width,items).unwrap());
                }
            }
        }
        for unit in [RelativeUnit::Second,RelativeUnit::Minute,RelativeUnit::Hour,RelativeUnit::Day,RelativeUnit::Week,RelativeUnit::Month,RelativeUnit::Quarter,RelativeUnit::Year] {
            for width in [RelativeWidth::Long,RelativeWidth::Short,RelativeWidth::Narrow] {
                for x in [-1.,0.,1.,2.5] {
                    println!("relative {tag} {unit:?} {width:?} {x} {:?}",c.format_relative_time(tag,unit,width,RelativeNumeric::Auto,x).unwrap());
                }
            }
        }
        println!("case {tag} {:?} {:?}",c.to_locale_upper_case(tag,"i Straße").unwrap(),c.to_locale_lower_case(tag,"I İ ΣΟΣ").unwrap());
        println!("counts {tag} {} {:?}",c.formatter_builds(),c.cache_len());
    }
    for tag in ["en-US","de","fr","ja"] {
        for notation in [NumberNotation::Standard,NumberNotation::CompactShort,NumberNotation::CompactLong] {
            for style in [NumberStyle::Decimal,NumberStyle::Percent,NumberStyle::Currency{code:"usd".into(),display:CurrencyDisplay::Symbol},NumberStyle::Currency{code:"JPY".into(),display:CurrencyDisplay::Code},NumberStyle::Currency{code:"EUR".into(),display:CurrencyDisplay::NarrowSymbol}] {
                for x in [0.5,0.825,1234.56,12300.,9274743.,-1200.,f64::NAN,f64::NEG_INFINITY] {
                    println!("notation {tag} {notation:?} {style:?} {x} {:?}",c.format_number(tag,&NumberOptions{style:style.clone(),notation,..Default::default()},x).unwrap());
                }
            }
        }
    }
    for i in 0..100 {
        for tag in [format!("en-US-x-v{i}"),format!("en-{i:03}")] {
            c.validate_number_options(&tag,&Default::default()).unwrap();
            println!("step {tag} {} {:?}",c.formatter_builds(),c.cache_len());
        }
    }
    for tag in ["bad locale!!!","en-US","en-u-nu-arab","en-X-a","en_US","fr-CA","not-a-locale","en-u-ca-gregory"] {
        println!("valid {tag} {}",c.validate_locale(tag).is_ok());
    }
}
