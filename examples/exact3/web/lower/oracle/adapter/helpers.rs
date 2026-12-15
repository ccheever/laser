fn output(mut write: impl FnMut(&mut [u8]) -> i64) -> String {
    let mut buf = vec![0; 256];
    loop {
        let n = write(&mut buf);
        if n == -1 {
            buf.resize(buf.len()*2,0);
            continue;
        }
        buf.truncate(usize::try_from(n).unwrap());
        return String::from_utf8(buf).unwrap();
    }
}

fn immutable_source(i: usize) -> &'static str {
    // Borrow the original K literal for the exact &'static str ABI.
    // Every request must still execute the K operation and agree bytewise.
    let value=output(|buf|lower_abi::web_lower_helper_source(i as u32,buf).unwrap());
    let backing=JS[i];
    assert_eq!(backing.as_bytes(),value.as_bytes());
    &backing[..value.len()]
}

impl Helper {
    pub(crate) fn measure_value() -> &'static str {
        immutable_source(17)
    }
    pub(crate) fn source(self) -> &'static str {
        immutable_source(self as usize)
    }
    pub(crate) fn require(self, plan: &Plan) {
        let bits = &plan.facts.expr_helpers;
        bits.set(bits.get().with(self));
    }
    pub(crate) fn needed(self, plan: &Plan) -> bool {
        plan.facts.expr_helpers.get().has(self)
    }
}

pub(crate) fn function_helper(f: Stdlib) -> Option<Helper> {
    Helper::ALL.get(lower_abi::web_function_helper(f as u8).unwrap() as usize).copied()
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Helpers(u32);

impl Helpers {
    pub(crate) fn with(self, helper: Helper) -> Self {
        Self(lower_abi::web_lower_with(self.0, helper as u32).unwrap())
    }
    fn has(self, helper: Helper) -> bool {
        lower_abi::web_lower_has(self.0, helper as u32).unwrap()
    }
    pub(crate) fn union(self, other: Self) -> Self {
        Self(lower_abi::web_lower_union(self.0, other.0).unwrap())
    }
    pub(crate) fn definitions(self, development: bool, has_equality: bool) -> Checked<String> {
        Ok(output(|buf| lower_abi::web_lower_definitions(self.0,development,has_equality,buf).unwrap()))
    }
}

pub(crate) fn concat_fits(left: &str, right: &str) -> String {
    output(|buf|lower_abi::web_concat_fits(left.as_bytes(),right.as_bytes(),buf).unwrap())
}
pub(crate) fn checked_concat(left: &str, right: &str) -> String {
    output(|buf|lower_abi::web_checked_concat(left.as_bytes(),right.as_bytes(),buf).unwrap())
}
