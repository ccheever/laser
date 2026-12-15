// Identical public calls on the pinned crate and the K-backed consumer.
// Each output names its input to make the first difference reproducible.
use exact_js_intl_catalogue::*;
use icu_provider::{buf::BufferMarker,prelude::*};
use StyleLength::*;
use NumberNotation::*;
use CurrencyDisplay::*;
use NumberStyle::*;

fn date(c:&mut IntlCatalogue,t:&str,d:Option<StyleLength>,h:Option<StyleLength>,z:&str,x:i64){
 let o=DateTimeOptions { date_style:d,time_style:h,time_zone:(!z.is_empty()).then(||z.to_owned()) };
 println!("date {t} {d:?} {h:?} {z} {x} {:?} {:?}",c.validate_datetime_options(t,&o),c.format_datetime(t,&o,x));
}
fn num(c:&mut IntlCatalogue,t:&str,style:NumberStyle,notation:NumberNotation,x:f64){
 let o=NumberOptions{style,notation,..Default::default()};
 println!("number {t} {:?} {notation:?} {x:?} {:?}",o.style,c.format_number(t,&o,x));
}
fn money(code:&str,display:CurrencyDisplay)->NumberStyle{
 Currency{code:code.to_owned(),display}
}
fn cases(c:&mut IntlCatalogue){
 for t in ["zh-TW","zh-Hant","zh-HK","zh-Hant-u-ca-roc","zh","zh-TW-u-hc-h23"]{
  for h in 0..24{date(c,t,None,Some(Short),"",h*3600000);}
 }
 for (t,d,h,z,x) in [
 ("en",Some(Medium),Medium,"America/Montevideo",-2000000000000),
 ("en",Some(Medium),Medium,"Africa/Monrovia",0),
 ("de",Some(Medium),Medium,"Europe/Berlin",-2500000000000),
 ("en",Some(Medium),Medium,"America/New_York",-2800000000000),
 ("pt-PT",Some(Full),Short,"Europe/Athens",-62135596800000),
 ("en-u-nu-zzzz",Some(Short),Long,"America/Regina",-1955795409951),
 ("en",Some(Short),Long,"America/Whitehorse",-536457600000),
 ("en",None,Full,"America/Fort_Wayne",-651579694241),
 ("es-419",None,Short,"Atlantic/Madeira",-459122716139),
 ("de-CH",Some(Full),Long,"Portugal",-488963328672),
 ("en",Some(Medium),Medium,"America/Boise",-1594939543740),
 ]{date(c,t,d,Some(h),z,x);}
 for t in ["en-u-rg-thai","en-u-rg-thzzzz","en-u-sd-thai","en-US-u-rg-thai","ps-u-sd-abc","fa-u-sd-abc","th-u-sd-abc","th-u-rg-uszzzz","ps-u-rg-abc","dmh-AF-u-rg-deva","ps","fa","th","en-u-rg-irzzzz"]{
 date(c,t,Some(Medium),None,"",1700000000000);
 date(c,t,Some(Short),Some(Short),"",1700000000000);
 }
 for t in ["he-u-ca-hebrew","en-u-ca-hebrew"]{
 date(c,t,Some(Medium),None,"",-225101774791148);
 date(c,t,Some(Full),None,"",-368395001507207);
 }
 for x in [951782400000,-11670998400000,13574563200000] {date(c,"en",Some(Long),Some(Medium),"",x);}
 for t in ["ar-u-nu-arab","ar","ar-SA","ar-u-nu-latn","fa","fa-u-nu-latn"]{
  for n in [Standard,CompactShort,CompactLong]{
   for display in [Code,Symbol,NarrowSymbol]{num(c,t,money("USD",display),n,-398.);}
  }
  num(c,t,money("USD",Symbol),Standard,12.5);
  num(c,t,money("CHF",NarrowSymbol),CompactShort,958.);
  for x in [9999.,9999.999,10000.] {num(c,t,Decimal,CompactLong,x);}
  num(c,t,Percent,CompactShort,99.5);
 }
 for x in [999999999.,1000000000.,999999999999.]{num(c,"es",Decimal,CompactShort,x);}
 num(c,"es",Percent,CompactShort,99999999.);
}
fn marker(name:&'static str,single:bool)->DataMarkerInfo{
 let mut m=DataMarkerInfo::from_id(icu_provider::marker::DataMarkerId::from_name(name).unwrap());
 m.is_singleton=single;m
}
fn fallback(p:&PostcardBlobProvider,all:bool){
 let test=marker("FallbackV1",false);
 let likely=marker("LocaleLikelySubtagsLanguageV1",true);
 let parents=marker("LocaleParentsV1",true);
 let raw=|info| DynamicDataProvider::<BufferMarker>::load_data(p,info,DataRequest::default()).unwrap().payload.get().to_vec();
 let a=raw(likely);
 let b=raw(parents);
 for (id,table) in [("parents",&b),("likely",&a)]{
  let mut data=table.clone();
  for i in 0..=table.len(){
   for bit in 0..9 {
    if bit<8 && i==table.len(){continue}
    if !all && !(id=="parents" && i==38 && bit==0 || id=="likely" && i==281 && bit==7){continue}
    if bit<8{data[i]^=1<<bit;}
    let v=if bit==8{&data[..i]}else{&data[..]};
    let mut builder=BlobBuilder::new();
    for (n,loc) in ["und","en-001","und-Hant","sr-Latn"].into_iter().enumerate(){
     builder.insert_entry(test,None,loc,"",vec![n as u8+1]);
    }
    builder.insert_entry(likely,None,"","",if id=="likely"{v.to_vec()}else{a.clone()});
    builder.insert_entry(parents,None,"","",if id=="parents"{v.to_vec()}else{b.clone()});
    let blob=builder.finish().unwrap();
    let provider=PostcardBlobProvider::from_bytes(&blob).unwrap();
    for t in ["en-AU","sr-ME","zh-TW"]{
      let locale=t.parse().unwrap();
      let mut req=DataRequest::default();
      req.id=DataIdentifierBorrowed::for_locale(&locale);
      let r=DynamicDataProvider::<BufferMarker>::load_data(&provider,test,req);
      println!("fallback {id} {i}.{bit} {t} {:?}",r.map(|r|(r.metadata.locale,r.payload.get().to_vec())).map_err(|e|e.kind));
    }
    if bit<8{data[i]^=1<<bit;}
   }
  }
 }
}
fn main(){
 let root=std::path::PathBuf::from(std::env::var("INTL_WORK").unwrap()).join("data");
 for file in ["pruned.bin","calendars.bin"]{
  println!("asset {file}");
  let mut c=IntlCatalogue::from_postcard(&std::fs::read(root.join(file)).unwrap()).unwrap();
  cases(&mut c);
  if file=="pruned.bin"{fallback(c.provider(),std::env::args().any(|s|s=="all"));}
 }
}
