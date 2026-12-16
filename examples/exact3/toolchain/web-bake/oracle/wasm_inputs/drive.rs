// The three runners of wasm_inputs.rs: the stock crate, wasmi driven as
// interpreter.rs drives it (for fuel), and K through its ABI.
// Included into wasm_inputs.rs.

#[derive(PartialEq, Debug)]
enum Outcome {
    Reply(Vec<u8>),
    Refused(String, String, Option<String>),
}

// The stock crate: compile refusal or batch outcomes.
fn stock(wasm: &[u8], inputs: &[Vec<u8>]) -> Vec<Outcome> {
    let work = Work::default();
    let module = match Module::compile(wasm, &work) {
        Ok(m) => m,
        Err(e) => return vec![Outcome::Refused(e.id.into(), e.detail, e.source)],
    };
    let mut batch = module.batch(&work);
    let mut out = Vec::new();
    for input in inputs {
        match batch.evaluate(input) {
            Ok(r) => out.push(Outcome::Reply(r)),
            Err(e) => {
                out.push(Outcome::Refused(e.id.into(), e.detail, e.source));
                return out;
            }
        }
    }
    if let Err(e) = batch.finish() {
        out.push(Outcome::Refused(e.id.into(), e.detail, e.source));
    }
    out
}

// wasmi directly, as interpreter.rs drives it, recording fuel after
// every evaluation (successful or not).
struct WInst {
    store: wasmi::Store<wasmi::StoreLimits>,
    memory: wasmi::Memory,
    alloc: wasmi::TypedFunc<u32, u32>,
    free: wasmi::TypedFunc<(u32, u32), ()>,
    answer: wasmi::TypedFunc<(u32, u32, u32), u64>,
    data: u32,
}
fn w_open(engine: &wasmi::Engine, m: &wasmi::Module, fuel: &mut Vec<u64>) -> Option<WInst> {
    use wasmi::*;
    let limits = StoreLimitsBuilder::new()
        .memory_size(64 << 20)
        .table_elements(1 << 20)
        .memories(1)
        .instances(1)
        .build();
    let mut store = Store::new(engine, limits);
    store.limiter(|l| l);
    store.set_fuel(FUEL).unwrap();
    let inst = match Linker::new(engine).instantiate_and_start(&mut store, m) {
        Ok(i) => i,
        Err(_) => {
            fuel.push(store.get_fuel().unwrap());
            return None;
        }
    };
    let fail = |store: &Store<StoreLimits>, fuel: &mut Vec<u64>| {
        fuel.push(store.get_fuel().unwrap());
        None
    };
    let Some(memory) = inst.get_memory(&store, "memory") else { return fail(&store, fuel) };
    let Ok(alloc) = inst.get_typed_func(&store, "alloc") else { return fail(&store, fuel) };
    let Ok(free) = inst.get_typed_func(&store, "free") else { return fail(&store, fuel) };
    let Ok(answer) = inst.get_typed_func(&store, "answer") else { return fail(&store, fuel) };
    let Ok(open) = inst.get_typed_func::<(), u32>(&store, "open") else { return fail(&store, fuel) };
    let Ok(data) = open.call(&mut store, ()) else { return fail(&store, fuel) };
    Some(WInst { store, memory, alloc, free, answer, data })
}
impl WInst {
    fn eval(&mut self, input: &[u8], fuel: &mut Vec<u64>) -> Option<Vec<u8>> {
        let r = self.eval_inner(input);
        fuel.push(self.store.get_fuel().unwrap());
        r
    }
    fn eval_inner(&mut self, input: &[u8]) -> Option<Vec<u8>> {
        let len = input.len() as u32;
        let off = self.alloc.call(&mut self.store, len).ok()?;
        self.memory.write(&mut self.store, off as usize, input).ok()?;
        let span = self.answer.call(&mut self.store, (self.data, off, len)).ok()?;
        let (start, size) = (span as u32 as usize, (span >> 32) as usize);
        let end = start.checked_add(size).filter(|_| size <= 16 << 20)?;
        let bytes = self.memory.data(&self.store).get(start..end)?.to_vec();
        Value::from_bytes(&bytes).ok()?;
        self.free.call(&mut self.store, (off, len)).ok()?;
        self.free.call(&mut self.store, (start as u32, size as u32)).ok()?;
        Some(bytes)
    }
}
fn wasmi_fuel(wasm: &[u8], inputs: &[Vec<u8>]) -> Vec<u64> {
    let mut config = wasmi::Config::default();
    config.consume_fuel(true);
    let engine = wasmi::Engine::new(&config);
    let mut fuel = Vec::new();
    let Ok(m) = wasmi::Module::new(&engine, wasm) else { return fuel };
    let mut last: Option<WInst> = None;
    let mut first: Option<(Vec<u8>, Vec<u8>)> = None;
    for input in inputs {
        let Some(mut fresh) = w_open(&engine, &m, &mut fuel) else { return fuel };
        let Some(answer) = fresh.eval(input, &mut fuel) else { return fuel };
        if let Some(mut prev) = last.take() {
            prev.store.set_fuel(FUEL).unwrap();
            if prev.eval(input, &mut fuel).as_deref() != Some(&answer[..]) {
                return fuel;
            }
            if let Some((req, ans)) = first.take() {
                prev.store.set_fuel(FUEL).unwrap();
                if prev.eval(&req, &mut fuel).as_deref() != Some(&ans[..]) {
                    return fuel;
                }
            }
        } else {
            first = Some((input.clone(), answer));
        }
        last = Some(fresh);
    }
    if let (Some((req, _)), Some(mut prev)) = (first.take(), last.take()) {
        prev.store.set_fuel(FUEL).unwrap();
        prev.eval(&req, &mut fuel);
    }
    fuel
}

// K through its ABI, driven in the order of interpreter.rs.
struct KInst {
    state: Vec<u64>,
    mem: Vec<u8>,
}
const IDS: [&str; 8] = [
    "web.rust-bake-imports",
    "web.rust-bake-start",
    "web.rust-bake-wasm",
    "web.rust-bake-memory",
    "web.rust-bake-table",
    "web.rust-bake-execution",
    "web.rust-bake-history",
    "web.rust-bake-reply",
];
fn k_refusal(code: u32, ctx: [u64; 2], buf: &mut [u8], source: Option<&str>) -> Outcome {
    let mut id = [0u8; 64];
    let n = wb_id(code, &mut id).unwrap() as usize;
    let id = IDS.iter().find(|x| x.as_bytes() == &id[..n]).expect("K identifier").to_string();
    let len = wb_error(code, ctx[0], ctx[1], buf).unwrap() as usize;
    Outcome::Refused(id, String::from_utf8(buf[..len].to_vec()).unwrap(), source.map(Into::into))
}
fn k_run(wasm: &[u8], inputs: &[Vec<u8>], fuel: &mut Vec<u64>) -> Vec<Outcome> {
    let mut idx = vec![0u32; wb_words(wasm.len() as u32).unwrap() as usize];
    let mut msg = vec![0u8; 512 + wasm.len()];
    let code = wb_compile(wasm, &mut idx, &mut msg).unwrap();
    if code != 0 {
        return vec![k_refusal(code, [0; 2], &mut msg, None)];
    }
    let mut engine = vec![0u8; wb_engine(&idx).unwrap() as usize];
    let storage = wb_storage(&idx).unwrap() as usize;
    let capacity = wb_capacity(&idx).unwrap() as usize;
    let mut out = Vec::new();
    let mut last: Option<KInst> = None;
    let mut first: Option<(String, Vec<u8>, Vec<u8>)> = None;
    let mut text = vec![0u8; 1024];
    // As the adapter sizes it: the value budget or the memory, if smaller.
    let mut reply = vec![0u8; capacity.min(16 << 20)];
    let mut eval = |inst: &mut KInst, fresh: bool, input: &[u8], engine: &mut Vec<u8>, fuel: &mut Vec<u64>| -> Result<Vec<u8>, (u32, [u64; 2])> {
        let mut ctx = [0u64; 2];
        let s = wb_evaluate(wasm, &idx, engine, &mut inst.state, &mut inst.mem, fresh, input, &mut reply, &mut ctx).unwrap();
        fuel.push(inst.state[2]);
        if s != 0 { Err((s, ctx)) } else { Ok(reply[..ctx[0] as usize].to_vec()) }
    };
    for input in inputs {
        let mut ctx = [0u64; 2];
        let s = wb_request(input, true, &mut ctx).unwrap();
        if s != 0 {
            out.push(k_refusal(s, ctx, &mut text, None));
            return out;
        }
        let source = std::str::from_utf8(&input[ctx[1] as usize..][..ctx[0] as usize]).unwrap().to_string();
        let mut fresh = KInst { state: vec![0; storage], mem: vec![0; capacity] };
        let answer = match eval(&mut fresh, true, input, &mut engine, fuel) {
            Ok(a) => a,
            Err((s, c)) => {
                out.push(k_refusal(s, c, &mut text, Some(&source)));
                return out;
            }
        };
        if let Some(mut prev) = last.take() {
            let mut replay = |prev: &mut KInst, req: &[u8], want: &[u8], src: &str, engine: &mut Vec<u8>, fuel: &mut Vec<u64>| -> Option<Outcome> {
                match eval(prev, false, req, engine, fuel) {
                    Err((s, c)) => Some(k_refusal(s, c, &mut text, Some(src))),
                    Ok(got) => {
                        let s = wb_replay(want, &got).unwrap();
                        if s != 0 { Some(k_refusal(s, [0; 2], &mut text, Some(src))) } else { None }
                    }
                }
            };
            if let Some(r) = replay(&mut prev, input, &answer, &source, &mut engine, fuel) {
                out.push(r);
                return out;
            }
            if let Some((src, req, ans)) = first.take() {
                if let Some(r) = replay(&mut prev, &req, &ans, &src, &mut engine, fuel) {
                    out.push(r);
                    return out;
                }
            }
        } else {
            first = Some((source.clone(), input.clone(), answer.clone()));
        }
        out.push(Outcome::Reply(answer));
        last = Some(fresh);
    }
    if let (Some((src, req, ans)), Some(mut prev)) = (first.take(), last.take()) {
        match eval(&mut prev, false, &req, &mut engine, fuel) {
            Err((s, c)) => out.push(k_refusal(s, c, &mut text, Some(&src))),
            Ok(got) => {
                let s = wb_replay(&ans, &got).unwrap();
                if s != 0 {
                    out.push(k_refusal(s, [0; 2], &mut text, Some(&src)));
                }
            }
        }
    }
    out
}

// wasmi's element-segment message embeds a process-global store counter.
fn normalize(o: &mut Outcome) -> bool {
    if let Outcome::Refused(_, d, _) = o {
        if let Some(a) = d.find("StoreId(") {
            if let Some(b) = d[a..].find(')') {
                d.replace_range(a + 8..a + b, "?");
                return true;
            }
        }
    }
    false
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}
