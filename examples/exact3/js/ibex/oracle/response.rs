use super::*;
use exact_grants::policy::{AppGrantPolicy, ModuleGraphInput, ResolvedPolicy};
use std::{
    io::{self, Write},
    sync::Mutex,
};

struct Script {
    steps: Vec<i32>,
    observed: Arc<Mutex<Vec<i32>>>,
}
impl Read for Script {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let count = self.steps.remove(0);
        let mut reads = self.observed.lock().unwrap();
        reads.push(count);
        match count {
            -1 => Err(io::ErrorKind::Interrupted.into()),
            -2 => Err(io::ErrorKind::Other.into()),
            n => {
                buf[..n as usize].fill(64 + u8::try_from(reads.len()).unwrap());
                Ok(n as usize)
            }
        }
    }
}
#[test]
fn vectors() {
    let mut f = std::fs::File::create(std::env::var("IBX_RESPONSE").unwrap()).unwrap();
    for (i, (steps, headroom, stale)) in [
        (vec![0], 0, false),
        (vec![2, 3, 0], 5, false),
        (vec![2, -1, 2, 0], 6, false),
        (vec![4, 2], 5, false),
        (vec![3, -2], 5, false),
        (vec![65], 70, false),
        (vec![0], 3, true),
        (vec![-2], 2, true),
        (vec![3], 5, true),
    ]
    .into_iter()
    .enumerate()
    {
        let session = CapSecSession::new(build_resolved_policy());
        let op = Operation::FetchMethod {
            origin: Origin::new("https", "api.example.com", 443),
            method: HttpMethod::Get,
        };
        let lease = session
            .authorize_op("sdk-a@1.0.0", &op, BudgetDebit::one_call())
            .unwrap();
        if stale {
            session.reset_session();
        }
        let observed = Arc::new(Mutex::new(Vec::new()));
        let input = Script {
            steps,
            observed: observed.clone(),
        };
        let result = read_response(&session, &lease, Box::new(input), headroom);
        let status = match &result {
            Ok(_) => 4,
            Err(CarrierError::Denied(_)) => 5,
            Err(CarrierError::HeapBudgetExceeded(_)) => 6,
            Err(CarrierError::Transport(_)) => 7,
            other => panic!("{other:?}"),
        };
        let reads = observed.lock().unwrap();
        writeln!(f,"@export_abi\npub fn test_ibx_receive_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar state: FixedArray[u64, 4]=fixed_new()\n\tvar scratch: FixedArray[u8, 1]=fixed_new()").unwrap();
        let call = |answer: u32, data: &str, dest: &str| {
            format!(
                "ibx_receive(edit state: state.as_mut_slice(), headroom: {headroom}, answer: {answer}, chunk: b\"{data}\", edit tail: {dest}.as_mut_slice())"
            )
        };
        writeln!(f, "\tif {}!=1: return false", call(0, "", "scratch")).unwrap();
        let mut at = 0;
        for (j, &n) in reads.iter().enumerate() {
            let chunk = String::from_utf8(vec![65 + j as u8; n.max(0) as usize]).unwrap();
            let terminal = j + 1 == reads.len();
            let code = if terminal {
                status
            } else if n < 0 {
                1
            } else {
                3
            };
            let denied = (terminal && status == 5) as u32;
            writeln!(
                f,
                "\tif {}!=2 or state[2]!={}: return false",
                call(u32::try_from((-n).max(0)).unwrap(), &chunk, "scratch"),
                chunk.len()
            )
            .unwrap();
            writeln!(
                f,
                "\tif {}!={code}: return false",
                call(denied, &chunk, "scratch")
            )
            .unwrap();
            if code == 3 {
                writeln!(
                    f,
                    "\tvar buf{j}: FixedArray[u8, {}]=fixed_new()",
                    chunk.len()
                )
                .unwrap();
                writeln!(
                    f,
                    "\tif {}!=1: return false",
                    call(0, &chunk, &format!("buf{j}"))
                )
                .unwrap();
                if let Ok(bytes) = &result {
                    for (pos, x) in bytes[at..at + chunk.len()].iter().enumerate() {
                        writeln!(f, "\tif buf{j}[{pos}]!={x}: return false").unwrap();
                    }
                }
                at += chunk.len();
            }
        }
        writeln!(f, "\treturn state[1]=={at}").unwrap();
    }
}
