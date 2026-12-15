// Included after each pinned fixture. Each call goes through the original API.
mod capture {
    use exact_plan::{table_id, Code, CodeError, Plan, PlanError};
    use std::{cell::RefCell, fs::File, io::Write};
    thread_local! {
        static OUTPUT: RefCell<Option<File>> = const { RefCell::new(None) };
    }
    pub fn start(name: &str) {
        begin_rows(name);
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
        record_code(p, c, &result);
        result
    }
    pub fn record_code(p: &Plan, c: Code, result: &Result<(), CodeError>) {
        let packed = u128::from(c.offset) | (u128::from(c.len) << 32);
        save(4, packed, &p.encode(), &[], result.as_ref().err().map(|e| format!("{e:?}")).unwrap_or_default());
    }
    pub fn launch(p: &Plan) -> exact_plan::launch_set::LaunchSet {
        let set = exact_plan::launch_set::LaunchSet::derive(p);
        record_launch(p, &set);
        set
    }
    pub fn record_launch(p: &Plan, set: &exact_plan::launch_set::LaunchSet) {
        let mut output = Vec::new();
        Fields::default().launches(set);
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
    use exact_plan::collection::{Admission, CollectionPlan, Declaration, Error};
    pub fn record_collection(kind: u8, b: &[u8], admission: Admission, result: &Result<CollectionPlan, Error>) {
        Fields::default().decoded(kind, result);
        let purpose = match admission {
            Admission::Open => 0,
            Admission::NoPort => 1,
            Admission::InPlace => 2,
        };
        match result {
            Ok(p) => {
                let mut out = p.plan().encode();
                let mut record = u32::try_from(out.len()).unwrap().to_le_bytes().to_vec();
                record.append(&mut out);
                let projection = (p.declaration(), p.projected_order(), p.account_partition(), p.paging());
                record.extend(format!("{projection:?}").as_bytes());
                save(kind, purpose, b, &record, String::new());
            }
            Err(e) => save(kind, purpose, b, &[], format!("{e:?}")),
        }
    }
    pub fn selected_decode(b: &[u8], a: Admission) -> Result<CollectionPlan, Error> {
        let result = CollectionPlan::decode(b, a);
        record_collection(7, b, a, &result);
        result
    }
    pub fn selected_decode_extended(b: &[u8], a: Admission) -> Result<CollectionPlan, Error> {
        let result = CollectionPlan::decode_extended(b, a);
        record_collection(8, b, a, &result);
        result
    }
    pub fn selected_decode_flat(b: &[u8], a: Admission) -> Result<CollectionPlan, Error> {
        let result = CollectionPlan::decode_flat(b, a);
        record_collection(9, b, a, &result);
        result
    }
    pub fn selected_encode(p: &Plan, decls: &[Declaration]) -> Result<Vec<u8>, Error> {
        let result = CollectionPlan::encode(p, decls);
        Fields::default().encode(decls);
        let wire = p.encode();
        let mut input = u32::try_from(wire.len()).unwrap().to_le_bytes().to_vec();
        input.extend(wire);
        input.extend(format!("{decls:?}").as_bytes());
        match &result {
            Ok(b) => save(10, 0, &input, b, String::new()),
            Err(e) => save(10, 0, &input, &[], format!("{e:?}")),
        }
        result
    }
    pub fn decode_snapshot(b: &[u8], name: &str) -> Result<Plan, PlanError> {
        assert_eq!(name, "snapshot");
        record(11, table_id::ALL_MASK, b, Plan::decode_snapshot(b, name))
    }
}
