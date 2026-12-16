// Arguments and result slots are immutable loans. The only retained
// Rust state is the producer session, the OS buffers and the transcript.
struct Options<'a>(&'a str, &'a [u32;10]);

impl<'a> Options<'a> {
    fn path(&self, offset:u32) -> &'a str {
        self.0[offset as usize..].split_once('\0').unwrap().0
    }
    fn get(&self, i:usize) -> Option<&'a str> {
        (self.1[i]!=u32::MAX).then(||self.path(self.1[i]))
    }
    fn has(&self, bit:u32) -> bool { self.1[2]&bit != 0 }
}

#[cfg(test)]
fn options(args: &[String]) -> Option<()> {
    let bytes: Vec<u8> = args.iter().flat_map(|arg| arg.bytes().chain([0])).collect();
    let mut slots=[0;10];
    (crate::k_dispatch::cli_main(&[b"build\0".as_slice(),&bytes].concat(),&mut slots).unwrap()==0).then_some(())
}

struct Effects<'a> {
    args: &'a [u8],
    log: Vec<i64>,
    ticket: [u32;10],
}

impl Effects<'_> {
    fn request(&mut self) -> u32 {
        let status=crate::k_build_flow::cli_build_step(self.args,1,1,&self.log,&mut self.ticket).unwrap();
        assert_eq!(status,0);
        self.ticket[3]
    }
    fn done(&mut self,value:i64) {
        self.log.extend(self.ticket[..3].iter().copied().map(i64::from));
        self.log.extend([value,self.ticket[3] as i64]);
    }
    fn finish(&mut self) -> u8 {
        self.done(0);
        assert_eq!(self.request(),0);
        self.ticket[9] as u8
    }
}

pub(super) fn run(args:&str, slots:&[u32;10]) -> ExitCode {
    let options=Options(args,slots);
    let mut effects=Effects {args:args.as_bytes(),log:Vec::new(),ticket:[0;10]};
    let input=options.get(0).unwrap();
    let mut session=contract::CompileSession::new();
    let mut text=String::new();
    loop {
        match effects.request() {
            30 => {
                if let Err(cause)=std::io::Read::read_to_string(&mut std::io::stdin(),&mut text) {
                    return report(&error("contract-build-stdin",format!("stdin: {cause}"),Some(input)),options.has(1),1);
                }
                effects.done(0);
            }
            31 => {
                session.set_contract_overlay(options.path(effects.ticket[4]),std::mem::take(&mut text));
                effects.done(0);
            }
            32 => return build(&mut session,&options,&mut effects),
            35 => effects.done(parent(Path::new(input)).join("app.ts").exists() as i64),
            42 => return build_entry(&options,options.path(effects.ticket[4]),&mut effects),
            45 => {
                let module=parent(Path::new(input)).join("app.ts");
                return report(&error("contract-typescript-unsupported",
                    "widget entries do not support TypeScript data modules".into(),module.to_str()),
                    options.has(1),effects.finish());
            }
            _ => unreachable!(),
        }
    }
}

fn build(session:&mut contract::CompileSession, options:&Options, effects:&mut Effects) -> ExitCode {
    let input=options.get(0).unwrap();
    let json=options.has(1);
    let errors_only=options.has(2);
    let profile=if options.1[5]==1 {contract_lower::Profile::Terminal} else {contract_lower::Profile::Web};
    let target=options.get(7);
