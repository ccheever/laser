use exact_js_intl_catalogue::*;
use exact_js_intl_pack::{pack_base, PackFilter};
use icu_provider::prelude::*;
use icu_plurals::provider::*;
use icu_list::provider::*;
use icu_decimal::provider::*;
use icu_experimental::dimension::provider::percent::DecimalPercentV1;
use std::fmt::Write;

fn lit(bytes: &[u8]) -> String {
    let mut s = String::from("b\"");
    for b in bytes { write!(s, "\\x{b:02x}").unwrap(); }
    s.push('"');
    s
}

fn raw(cat:&IntlCatalogue,info:DataMarkerInfo,locale:&str,attr:&str)->String {
    let data_locale=locale.parse().unwrap();
    let mut req=DataRequest::default();
    req.id=DataIdentifierBorrowed::for_marker_attributes_and_locale(
        DataMarkerAttributes::try_from_str(attr).unwrap(),&data_locale);
    let result=DynamicDataProvider::<BufferMarker>::load_data(cat.provider(),info,req).unwrap();
    lit(result.payload.get())
}

fn start(name:&str) {
    println!("\n@export_abi\npub fn test_intl_{name}() -> bool:\n\tfacets no_gc, fuel");
}
fn writer() {println!("\tvar dst: FixedArray[u8, 512]=fixed_new()");}
fn answer(call:String,expected:&str) {
    println!("\tif {call}!={}: return false",expected.len());
    println!("\treturn dst.as_slice().eq_at(0, {})",lit(expected.as_bytes()));
}

fn main(){
    let blob=pack_base(&PackFilter{locales:Some(&["en-US","fr","de","es","zh","zh-Hant","tr","ja","ar","hi","ru","pl","pt-PT"]),calendars:Some(&["gregory"])}).unwrap();
    std::fs::write("pruned.bin",&blob).unwrap();
    let mut cat=IntlCatalogue::from_postcard(&blob).unwrap();
    for (i,(l,k)) in [("en",0),("ar",0),("ru",0),("pl",0),("fr",0),("en",1),("ja",1)].into_iter().enumerate(){
        start(&format!("plural_{i}"));
        let marker=[PluralsCardinalV1::INFO,PluralsOrdinalV1::INFO][k];
        println!("\tlet data: Slice[u8]={}",raw(&cat,marker,l,""));
        for v in [0.,-1.,2.,3.,5.,11.,22.,103.,0.5,1.2,1e6,1e25,f64::NAN]{
            let want=cat.select_plural(l,[PluralKind::Cardinal,PluralKind::Ordinal][k],v).unwrap();
            let cat_id=["zero","one","two","few","many","other"].iter().position(|s|*s==want).unwrap();
            println!("\tif intl_plural(data:, bits: {})!={cat_id}: return false",v.to_bits());
        }
        println!("\treturn true");
    }
    for (i,(l,k,w,items)) in [
        ("en",0,0,vec![]),("en",0,0,vec!["one"]),("en",0,0,vec!["a","b"]),
        ("en",0,0,vec!["","b","雪","d"]),("fr",1,1,vec!["a","b","c"]),
        ("zh",2,2,vec!["a","b"]),("es",0,0,vec!["uno","isla"]),
        ("es",0,0,vec!["a","hielo"]),("es",1,0,vec!["p","oso"]),
        ("ja",1,0,vec!["一","二","三"])].into_iter().enumerate(){
        let want=cat.format_list(l,[ListKind::Conjunction,ListKind::Disjunction,ListKind::Unit][k],
            [ListWidth::Long,ListWidth::Short,ListWidth::Narrow][w],&items).unwrap();
        start(&format!("list_{i}"));
        writer();
        let data=raw(&cat,[ListAndV1::INFO,ListOrV1::INFO,ListUnitV1::INFO][k],l,["W","S","N"][w]);
        println!("\tvar ends: FixedArray[u32, 8]=fixed_new()");
        let mut n=0;
        for (j,item) in items.iter().enumerate(){n+=item.len();println!("\tends[{j}]={n}");}
        answer(format!("intl_list(data: {data}, text: {}, ends: ends.as_slice().take({}), edit dst: dst.as_mut_slice())",
            lit(items.concat().as_bytes()),items.len()),&want);
    }
    for (i,(l,s,nu,v,style,group)) in [
        ("en","","latn",1234.5,0,true),("de","","latn",-1234567.5,0,true),
        ("fr","","latn",12345.6789,0,true),("es","","latn",1234.,0,true),
        ("hi","deva","deva",12345678.9,0,true),("ar","arab","arab",-12345.5,0,true),
        ("de","","latn",-0.1234,1,true),("tr","","latn",-0.005,1,true),
        ("en","","latn",1234.5,1,false),("en","","latn",-0.,0,true),
        ("ar","","latn",f64::INFINITY,1,true),("tr","","latn",f64::NEG_INFINITY,1,true),
        ("de","","latn",f64::NAN,0,true),("en","","latn",f64::NEG_INFINITY,0,true),
    ].into_iter().enumerate() {
        let locale=if s.is_empty(){ l.into() }else{ format!("{l}-u-nu-{nu}") };
        let options=NumberOptions{style:if style==0{NumberStyle::Decimal}else{NumberStyle::Percent},use_grouping:group,..Default::default()};
        let want=cat.format_number(&locale,&options,v).unwrap();
        start(&format!("number_{i}"));
        writer();
        let symbols=raw(&cat,DecimalSymbolsV1::INFO,l,s);
        let digits=raw(&cat,DecimalDigitsV1::INFO,"und",nu);
        let percent=raw(&cat,DecimalPercentV1::INFO,l,"");
        answer(format!("intl_number(symbols: {symbols}, digits: {digits}, percent: {percent}, bits: {}, style: {style}, grouping: {group}, minimum: 256, maximum: 256, edit dst: dst.as_mut_slice())",v.to_bits()),&want);
    }
}
