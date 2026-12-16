struct Recorded(Command);
impl Recorded {
    fn new(exe:&str) -> Self {Self(Command::new(exe))}
    fn arg(&mut self,s:&str)->&mut Self {self.0.arg(s);self}
    fn args<I,S>(&mut self,values:I)->&mut Self
        where I:IntoIterator<Item=S>,S:AsRef<std::ffi::OsStr> {
        self.0.args(values);self
    }
    fn current_dir(&mut self,root:&std::path::Path)->&mut Self {
        self.0.current_dir(root);self
    }
    fn output(&mut self)->std::io::Result<Output> {
        let o=self.0.output()?;
        let root=self.0.get_current_dir().unwrap().to_str().unwrap();
        let encode=|s:&str|crate::hex(&s.replace(root,"$APP"));
        let args=self.0.get_args().map(|s|encode(s.to_str().unwrap())).collect::<Vec<_>>().join(",");
        println!("cli\t{}\t{}\t{}\t{}",args,o.status.code().unwrap(),
            encode(std::str::from_utf8(&o.stdout).unwrap()),encode(std::str::from_utf8(&o.stderr).unwrap()));
        Ok(o)
    }
}
