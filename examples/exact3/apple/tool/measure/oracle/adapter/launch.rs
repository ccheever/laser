fn static_text(which:u32)->&'static str{
    let mut buf=[0;192];
    let n=k::at_measure_text(which,&mut buf).unwrap();
    match &buf[..n as usize] {
        b"core"=>"core",b"core-seed"=>"core-seed",b"current"=>"current",
        b"launch"=>"launch",b"stage"=>"stage",_=>unreachable!()
    }
}
use crate::measure_ffi as k;

fn distribution_value(d: &[u64]) -> Value {
    json!({"samplesMs":d[..10].iter().copied().map(f64::from_bits).collect::<Vec<_>>(),
        "medianMs":f64::from_bits(d[10]),"spreadMs":f64::from_bits(d[11])})
}
fn mark_failure(tag:u32)->Failure {
    match tag {
        1=>"the launch mark has no processStartUnix".into(),
        2=>"the launch mark has no presentTargetUnix".into(),
        3=>"the launch mark has no launchProxyMs".into(),
        4=>"the launch mark's difference is not its two times'".into(),
        5=>Failure::environment(CUT),
        6=>Failure::environment("the console carried the mark of another launch; run the reading again"),
        8=>Failure::environment(REFUSED),
        9=>Failure::environment(SECOND),
        10=>Failure::environment(FAILED),
        11=>Failure::environment(UNENDED),
        _=>panic!("invalid console result {tag}"),
    }
}
// -- pub fn read(value:
let field=|key:&str|value[key].as_f64().unwrap_or_default().to_bits();
let (a,b,c)=(field("processStartUnix"),field("presentTargetUnix"),field("launchProxyMs"));
let code=k::at_measure_mark(a,b,c).unwrap();
if code!=0 {return Err(mark_failure(code))}
Ok(Mark{product:product.into(),launch:launch.into(),process_start:f64::from_bits(a),present_target:f64::from_bits(b),ms:f64::from_bits(c)})
// -- pub fn schedule(
(0..2*(k::at_measure_rounds().unwrap()+1)).map(|index| {
    let pair=k::at_schedule(index).unwrap();
    ((pair/2) as usize,if pair&1==0 {Arm::Core}else{Arm::Current})
}).collect()
// -- fn admit(
let mut before=f64::NEG_INFINITY;
for (n,l) in launches.iter().enumerate() {
    let m=&l.mark;
    let status=k::at_measure_admit(n.try_into().unwrap(),l.round as u64,l.arm as u32,l.asked.as_bytes(),
        m.launch.as_bytes(),m.product.as_bytes(),m.process_start.to_bits(),before.to_bits()).unwrap();
    if status!=0 {
        let name=format!("{} of round {}",l.arm.name(),l.round);
        return Err(match status {
            1=>format!("{name} is launch {n}, out of the reading's order").into(),
            2=>Failure::environment(format!("{name} answered with the mark of another launch; run the reading again")),
            3=>Failure::environment(format!("{name} reported a product that is not its own; the two identifiers are in the other order, or one is not a product of the pair")),
            4=>Failure::environment(format!("{name} is not process-cold: its process began before the last launch's mark; run the reading again")),
            _=>unreachable!()
        });
    }
    before=m.present_target;
}
Ok(())
// -- pub fn statistics(
admit(launches)?;
let values:Vec<_>=launches.iter().map(|l|l.mark.ms.to_bits()).collect();
let mut d=[0;36];
if !k::at_statistics(&values,&mut d).unwrap() {
    return Err(format!("a reading is {} launches, not {} launches",schedule().len(),values.len()).into());
}
let mut buf=[0;192];
let n=k::at_measure_text(9,&mut buf).unwrap();
let pairing=std::str::from_utf8(&buf[..n as usize]).unwrap();
Ok(json!({"core":distribution_value(&d),"current":distribution_value(&d[12..]),"difference":distribution_value(&d[24..]),
"boundary":BOUNDARY,"pairing":pairing}))
// -- pub fn distribution(
let mut d=[0;12];
assert!(k::at_measure_distribution(&values.map(f64::to_bits),&mut d).unwrap());
distribution_value(&d)
// -- pub fn not_slower(
let median=reading["difference"]["medianMs"].as_f64().unwrap();
let spread=reading["difference"]["spreadMs"].as_f64().unwrap();
if k::at_not_slower(median.to_bits(),spread.to_bits()).unwrap(){Ok(())}
else{Err(format!("the core launches {median} ms later at the median of pairs spread {spread} ms"))}
// -- fn mark_in(
let mut scratch=vec![0;line.len()];
let mut d=[0;4];
match k::at_measure_console(line.as_bytes(),launch.as_bytes(),&mut scratch,&mut d).unwrap(){
    0=>None,
    7=>{scratch.truncate(d[3] as usize);
        Some(Ok(Mark{product:String::from_utf8(scratch).unwrap(),launch:launch.into(),
            process_start:f64::from_bits(d[0]),present_target:f64::from_bits(d[1]),ms:f64::from_bits(d[2])}))}
    code=>Some(Err(mark_failure(code)))
}
// -- fn is_identifier(
k::at_measure_identifier(value.as_bytes()).unwrap()
// -- fn is_bundle_identifier(
k::at_measure_bundle(value.as_bytes()).unwrap()
// -- pub fn of(args:
args.iter().find_map(|arg|match k::at_measure_command(arg.as_bytes()).unwrap(){
    0=>Some(Self::Stage),1=>Some(Self::Launch),_=>None
})
// -- pub fn template(
let mut buf=[0;128];
let n=k::at_measure_template(self as u32,&mut buf).unwrap();
std::str::from_utf8(&buf[..n as usize]).unwrap().split(' ').map(|word|match word{
    "cargo"=>"cargo","run"=>"run","--quiet"=>"--quiet","-p"=>"-p","exact-apple-tool"=>"exact-apple-tool","--"=>"--",
    "stage"=>"stage","launch"=>"launch","device"=>"device","core"=>"core","<directory>"=>"<directory>",
    "<core-identifier>"=>"<core-identifier>","<core-seed-identifier>"=>"<core-seed-identifier>",_=>unreachable!()
}).collect()
// -- pub fn read(mut launch:
let mut launches=Vec::new();
let mut bytes=[0;8];
getrandom::fill(&mut bytes).map_err(|e|format!("read a nonce: {e}"))?;
let nonce=u64::from_ne_bytes(bytes);
loop{
    let index=launches.len().try_into().unwrap();
    let mut buf=[0;40];
    let n=k::at_measure_read(index,nonce,&mut buf).unwrap();
    if n==0{break}
    let asked=String::from_utf8(buf[..usize::try_from(n).unwrap()].into()).unwrap();
    let pair=k::at_schedule(index).unwrap();
    let arm=if pair&1==0{Arm::Core}else{Arm::Current};
    let mark=launch(arm,&asked)?;
    launches.push(Launch{round:(pair/2) as usize,arm,asked,mark});
    admit(&launches)?;
}
statistics(&launches)
// -- fn ended(
loop {
    let status=child.try_wait().map_err(|e|e.to_string())?;
    match k::at_measure_wait(status.is_some(),Instant::now()>=until).unwrap(){
        0=>return Ok(status.map(|s|s.success())),
        1=>std::thread::sleep(Duration::from_millis(20)),
        2=>{let _=child.kill();child.wait().map_err(|e|e.to_string())?;return Ok(None)}
        _=>unreachable!()
    }
}
// -- pub fn name(self)
static_text(self as u32)
// -- pub fn product(self)
static_text(2+self as u32)
// -- pub fn verb(self)
static_text(4+self as u32)
