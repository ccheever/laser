impl Count {
    fn read(name:&str,bytes:&[u8])->Option<Self>{
        let unit=k::web_data_count_read(name.as_bytes(),bytes).unwrap().try_into().ok()?;
        #[cfg(test)]
        data_trace("count");
        Some(Self{name:name.into(),unit,#[cfg(test)] work:Default::default()})
    }
    fn run(&self,text:&str)->usize {
        let result=k::web_data_count_run(self.unit.into(),text.as_bytes()).unwrap();
        #[cfg(test)]
        for _ in 0..(result>>32) {self.work.visit()}
        result as u32 as usize
    }
}
impl DataSource for Count {
    fn query(&mut self, source:&str,args:&[Value])->Result<Value,DataError> {
        let text=args.first().and_then(Value::as_str);
        match k::web_data_query_status(self.name.as_bytes(),source.as_bytes(),args.len() as u32,text.is_some(),text.map_or(0,str::len) as u64).unwrap(){
            0=>{},
            1=>return Err(DataError::UnknownSource(source.into())),
            _=>return Err(DataError::BadArguments("Expected one string of at most 16 MiB".into()))
        }
        let text=text.unwrap();
        #[cfg(test)]
        self.observe_query(text);
        Ok(Value::Number(self.run(text) as f64))
    }
}
