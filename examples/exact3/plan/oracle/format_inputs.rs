// Included after each pinned fixture. Each call goes through the original API.
mod capture {
    use exact_plan::{table_id, Code, CodeError, Plan, PlanError};
    use std::{cell::RefCell, fs::File, io::Write};
    thread_local! {
        static OUTPUT: RefCell<Option<File>> = const { RefCell::new(None) };
    }
    pub fn start(name: &str) {
        OUTPUT.with(|f| f.replace(Some(File::create(format!("{name}.bin")).unwrap())));
    }
    fn save(kind: u8, mask: u128, input: &[u8], output: &[u8], error: String) {
        OUTPUT.with(|slot| {
            let mut slot = slot.borrow_mut();
            let f = slot.as_mut().unwrap();
            f.write_all(&[kind]).unwrap();
            f.write_all(&mask.to_le_bytes()).unwrap();
            for bytes in [input, output, error.as_bytes()] {
                let size = u32::try_from(bytes.len()).unwrap();
                f.write_all(&size.to_le_bytes()).unwrap();
                f.write_all(bytes).unwrap();
            }
        });
    }
    fn record(kind: u8, mask: u128, b: &[u8], result: Result<Plan, PlanError>) -> Result<Plan, PlanError> {
        match &result {
            Ok(p) => save(kind, mask, b, &p.encode(), String::new()),
            Err(e) => save(kind, mask, b, &[], format!("{e:?}")),
        }
        result
    }
    pub fn decode(b: &[u8]) -> Result<Plan, PlanError> {
        record(0, table_id::ALL_MASK, b, Plan::decode(b))
    }
    pub fn decode_static(b: &'static [u8]) -> Result<Plan, PlanError> {
        record(1, table_id::ALL_MASK, b, Plan::decode_static(b))
    }
    pub fn decode_admitted<const MASK: u128>(b: &[u8]) -> Result<Plan, PlanError> {
        record(2, MASK, b, Plan::decode_admitted::<MASK>(b))
    }
    pub fn decode_terminal(b: &[u8]) -> Result<Plan, PlanError> {
        record(3, table_id::ALL_MASK, b, Plan::decode_terminal(b))
    }
    pub fn check_code(p: &Plan, c: Code) -> Result<(), CodeError> {
        let result = p.check_code(c);
        let packed = u128::from(c.offset) | (u128::from(c.len) << 32);
        save(4, packed, &p.encode(), &[], result.as_ref().err().map(|e| format!("{e:?}")).unwrap_or_default());
        result
    }
    pub fn launch(p: &Plan) -> exact_plan::launch_set::LaunchSet {
        let set = exact_plan::launch_set::LaunchSet::derive(p);
        record_launch(p, &set);
        set
    }
    pub fn record_launch(p: &Plan, set: &exact_plan::launch_set::LaunchSet) {
        let mut output = Vec::new();
        for n in set.visits {
            output.extend(n.to_le_bytes());
        }
        output.extend(format!("{:?}", (&set.rows, &set.refused)).as_bytes());
        save(5, 0, &p.encode(), &output, String::new());
    }
    pub fn readonly(s: &str) -> bool {
        let answer = exact_plan::launch_set::is_readonly_graphql_document(s);
        save(6, 0, s.as_bytes(), &[answer.into()], String::new());
        answer
    }
}
