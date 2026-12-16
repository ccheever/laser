fn frame_launch(buf:&mut Vec<u8>,word:&str){
    buf.extend(u32::try_from(word.len()).unwrap().to_le_bytes());
    buf.extend(word.as_bytes());
}
fn series(launches:&[Launch],report:bool,dst:&mut [u64])->Result<()> {
    let mut wire=Vec::new();
    for l in launches {
        wire.extend((l.round as u64).to_le_bytes());
        wire.extend((l.arm as u32).to_le_bytes());
        frame_launch(&mut wire,&l.asked);
        frame_launch(&mut wire,&l.mark.launch);
        frame_launch(&mut wire,&l.mark.product);
        for f in [l.mark.process_start,l.mark.present_target,l.mark.ms]{
            wire.extend(f.to_bits().to_le_bytes());
        }
    }
    let result=k::at_measure_series(&wire,report,dst).unwrap();
    match result as u32{
        0=>Ok(()),
        1..=4=>{
            let n=(result>>32) as usize-1;
            let l=&launches[n];
            Err(admission_error(result as u32,n,l.arm,l.round))
        }
        5=>Err(format!("a reading is {} launches, not {} launches",schedule().len(),launches.len()).into()),
        _=>unreachable!()
    }
}
fn format_report(load:&[u64], report:&[u64])->String{
    let mut dst=vec![];
    let n=k::at_measure_lines_of(load,report,&mut dst).unwrap();
    dst.resize(u32::try_from(-n).unwrap() as usize,0);
    assert_eq!(k::at_measure_lines_of(load,report,&mut dst).unwrap(),-n);
    String::from_utf8(dst).unwrap()
}
fn report_words(reading:&Value)->[u64;36]{
    let mut words=[0;36];
    let bits=|v:&Value|v.as_f64().unwrap_or(f64::NAN).to_bits();
    for (chunk,name) in words.chunks_exact_mut(12).zip(["core","current","difference"]){
        let data=&reading[name];
        for (i,x) in chunk[..10].iter_mut().enumerate(){*x=bits(&data["samplesMs"][i])}
        chunk[10]=bits(&data["medianMs"]);
        chunk[11]=bits(&data["spreadMs"]);
    }
    words
}

fn admission_error(status:u32,n:usize,arm:Arm,round:usize)->Failure{
        let name=format!("{} of round {}",arm.name(),round);
        match status {
            1=>format!("{name} is launch {n}, out of the reading's order").into(),
            2=>Failure::environment(format!("{name} answered with the mark of another launch; run the reading again")),
            3=>Failure::environment(format!("{name} reported a product that is not its own; the two identifiers are in the other order, or one is not a product of the pair")),
            4=>Failure::environment(format!("{name} is not process-cold: its process began before the last launch's mark; run the reading again")),
            _=>unreachable!()
        }
}
fn distribution_report(d:&[u64])->Result<Value>{
let mut buf=[0;192];
let n=k::at_measure_text(9,&mut buf).unwrap();
let pairing=std::str::from_utf8(&buf[..n as usize]).unwrap();
Ok(json!({"core":distribution_value(&d),"current":distribution_value(&d[12..]),"difference":distribution_value(&d[24..]),
"boundary":BOUNDARY,"pairing":pairing}))
}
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
series(launches,false,&mut [])
// -- pub fn statistics(
let mut d=[0;36];
series(launches,true,&mut d)?;
distribution_report(&d)
// -- pub fn distribution(
let mut d=[0;12];
assert!(k::at_measure_distribution(&values.map(f64::to_bits),&mut d).unwrap());
distribution_value(&d)
// -- pub fn not_slower(
let median=reading["difference"]["medianMs"].as_f64().unwrap();
let spread=reading["difference"]["spreadMs"].as_f64().unwrap();
if k::at_not_slower(median.to_bits(),spread.to_bits()).unwrap(){Ok(())}
else{Err(format_report(&[],&[median.to_bits(),spread.to_bits()]))}
// -- fn lines_of(
format_report(&load.map(f64::to_bits),&report_words(reading)).split('\n').map(str::to_owned).collect()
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
let mut wire=vec![];
for arg in args {frame_launch(&mut wire,arg)}
match k::at_measure_command_of(&wire).unwrap(){0=>Some(Self::Stage),1=>Some(Self::Launch),_=>None}
// -- pub fn template(
let mut buf=[0;128];
let n=k::at_measure_template(self as u32,&mut buf).unwrap();
std::str::from_utf8(&buf[..n as usize]).unwrap().split(' ').map(|word|match word{
    "cargo"=>"cargo","run"=>"run","--quiet"=>"--quiet","-p"=>"-p","exact-apple-tool"=>"exact-apple-tool","--"=>"--",
    "stage"=>"stage","launch"=>"launch","device"=>"device","core"=>"core","<directory>"=>"<directory>",
    "<core-identifier>"=>"<core-identifier>","<core-seed-identifier>"=>"<core-seed-identifier>",_=>unreachable!()
}).collect()
// -- pub fn read(mut launch:
let mut job=[0;76];
assert!(k::at_measure_begin(1,23,&mut job).unwrap());
loop{
    let mut request=[0;8];
    let mut name=[0;40];
    match k::at_measure_request(&mut job,&mut request,&mut name).unwrap(){
        0=>break,
        1=>(),
        code=>panic!("bad launch transition {code}")
    }
    let mut reply=[0;8];
    reply[..4].copy_from_slice(&request[..4]);
    if request[2]==26 {
        let mut bytes=[0;8];
        let result=getrandom::fill(&mut bytes);
        reply[4]=result.is_err() as u64;
        reply[7]=8;
        let code=k::at_measure_accept(&mut job,&reply,false,u64::from_ne_bytes(bytes),0,0,0,b"",b"").unwrap();
        result.map_err(|e|format!("read a nonce: {e}"))?;
        assert_eq!(code,1);
        continue
    }
    assert_eq!(request[2],21);
    let arm=if request[3]==0 {Arm::Core}else{Arm::Current};
    let asked=std::str::from_utf8(&name[..request[6] as usize]).unwrap();
    let mark=match launch(arm,asked){
        Ok(m)=>m,
        Err(e)=>{
            reply[4]=1;
            assert_eq!(k::at_measure_accept(&mut job,&reply,false,0,0,0,0,b"",b"").unwrap(),6);
            return Err(e)
        }
    };
    let status=k::at_measure_accept(&mut job,&reply,false,0,mark.process_start.to_bits(),mark.present_target.to_bits(),mark.ms.to_bits(),
        mark.launch.as_bytes(),mark.product.as_bytes()).unwrap();
    if status>1 {return Err(admission_error(status-10,job[6] as usize,arm,job[6] as usize/2))}
}
let mut d=[0;36];
assert!(k::at_measure_report(&job,&mut d).unwrap());
distribution_report(&d)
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
