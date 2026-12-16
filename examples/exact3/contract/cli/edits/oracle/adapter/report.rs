    /// Serialize this check report in diagnostic order.
    pub fn to_json_value(&self) -> serde_json::Value {
        let mut data=Vec::new();
        let mut ends=Vec::new();
        for item in &self.diagnostics{
            serde_json::to_writer(&mut data,&item.to_json_value()).unwrap();
            ends.push(u32::try_from(data.len()).unwrap());
        }
        let errors=self.error_count()as u64;
        let bytes=wire_bytes(|dst|cli_k::wire::cli_check_report_to_json_value(
            self.file.as_bytes(),self.ok,errors,&data,&ends,dst).unwrap());
        serde_json::from_slice(&bytes).unwrap()
    }
}
