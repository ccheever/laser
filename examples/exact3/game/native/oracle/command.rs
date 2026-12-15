fn main(){
    let mut cases=Vec::<String>::new();
    for bad in ["","3,","4,4","4,2","1 --ticks 0","1 --ticks 1","-1","abc","1 --window",
        "1 --reload-stdio","1 --load s","1 --save s","1 --frames f","1 --capture-at 5","1,5,9",
        "0","0,1","0,0","2,1,not","18446744073709551615"]{
        cases.push(format!("--held --hash --screenshot out.png --capture-at {bad}"));
    }
    for s in ["","--held --ticks 60 --size 400x300 --scale 2","--ticks 60","--bogus","--size 400",
        "--seconds 0.125 --offscreen","--seconds +0.5","--size 2x3x4","--scale 0","--scale -1",
        "--scale 1e-50 --size 1e40x1e-100 --ticks 0","--seconds NaN","--scale inf","--seconds 1e999",
        "--size 0x1","--size 1x0","--size x2","--size 1x","--size nanx3","--held --hash --capture-at 3",
        "--capture-at 1","--held --capture-at 1 --screenshot a","--held --window","--held --offscreen",
        "--ticks 0","--held --seconds 1","--held --ticks +21 --ticks 1","--held --input a --input b",
        "--held --input a --screenshot b --report c --frames d --save e --load f --hash",
        "--held --ticks 18446744073709551616","--reload-stdio","--seed Unknown","--held --seed StampLate",
        "--held --seed PanicKeepsTicking --ticks 2","--held --input --held","--held --scale 2 --ticks 8",
        "--held --size 2x3 --ticks 3","--held --hash --screenshot x --capture-at 0,1 --unknown"]{
        cases.push(s.to_owned());
    }
    for flag in ["--hash","--window","--input","--screenshot","--report","--frames","--save","--load",
        "--ticks","--scale","--seconds","--size","--seed","--capture-at"]{
        cases.push(flag.into());
        cases.push(format!("{flag} 1"));
    }
    for text in cases {
        let args:Vec<_>=text.split_whitespace().map(str::to_string).collect();
        let mut output=vec![];
        let status=match Command::parse(args.clone()){
            Ok(c)=>{
                let path=|p:Option<PathBuf>|p.map_or(0,|v|args.iter().rposition(|x|v.as_os_str()==x.as_str()).unwrap() as u64+1);
                let sz=c.size.unwrap_or_default().map(|x|x.to_bits() as u64);
                output.extend([c.held as u64,c.hash as u64,c.offscreen as u64,c.window as u64,c.reload_stdio as u64,
                    path(c.input),path(c.screenshot),path(c.report),path(c.frames),path(c.save),path(c.load),
                    c.ticks,c.scale.unwrap_or_default().to_bits() as u64,c.seconds.unwrap_or_default().to_bits(),
                    sz[0],c.seed.map_or(0,|s|s as u64+1),c.capture_at.len() as u64,
                    ((c.scale.is_some()as u64)<<13)|((c.seconds.is_some()as u64)<<14)|((c.size.is_some()as u64)<<15),0,sz[1]]);
                output.extend(c.capture_at);
                0
            }
            Err(e) if e.contains("is not an option")=>1,
            Err(e) if e.contains("needs a value")=>2,
            Err(e) if e.contains("supplies all ticks")=>3,
            Err(e) if e.contains("grouped inspection")=>4,
            Err(e) if e.contains("add --held")=>5,
            Err(e) if e.contains("live clock")=>6,
            Err(e)=>panic!("{e}"),
        };
        print!("command {} {}",if args.is_empty(){"-".into()}else{args.join("|")},status);
        for v in output {print!(" {v}")}
        println!();
    }
}
