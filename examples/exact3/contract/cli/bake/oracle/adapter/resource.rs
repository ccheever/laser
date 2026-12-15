impl BakeScope<'_> {
    fn read_part(&self, i: usize, op: u8) -> Result<Value, Trap> {
        let loan = read_loan(self.state, i, op);
        let mut d = vec![0; loan.len() + 5];
        let n = cli_k::cli_bake_read(&loan, &mut d).unwrap();
        if d[0] == 1 {
            return Ok(self.state.resources[i].clone().unwrap());
        }
        Ok(Value::from_bytes(&d[1..usize::try_from(n).unwrap()]).unwrap())
    }
}
