use ss_bindings::ffi;

impl CompiledScreen {
    fn stream(&self, deltas: &[&[u8]], skeleton: bool) -> Vec<u8> {
        let mut raw = vec![];
        let ends: Vec<_> = deltas
            .iter()
            .map(|d| {
                raw.extend_from_slice(d);
                u32::try_from(raw.len()).unwrap()
            })
            .collect();
        let mut bytes = vec![0; self.stream_bytes.len() + raw.len() + 4 * deltas.len()];
        let status = ffi::ss_compiled_screen_encode_stream_with_deltas(
            &self.init_bytes,
            &self.skeleton_bytes,
            &raw,
            &self.done_bytes,
            &ends,
            skeleton,
            &mut bytes,
        )
        .unwrap();
        assert_eq!(status as u32, 0);
        bytes.truncate((status >> 32) as usize);
        bytes
    }
    pub fn encode_stream_with_deltas(&self, deltas: &[Vec<u8>]) -> Vec<u8> {
        self.stream(&deltas.iter().map(Vec::as_slice).collect::<Vec<_>>(), true)
    }
    pub fn encode_stream_with_delta(&self, delta: Option<&[u8]>) -> Vec<u8> {
        match delta {
            None => self.stream_bytes.clone(),
            Some(d) => self.stream(&[d], true),
        }
    }
    pub fn encode_delta_stream(&self, delta: &[u8]) -> Vec<u8> {
        self.stream(&[delta], false)
    }
}

#[derive(Clone, Debug)]
pub struct ScreenSession {
    compiled: CompiledScreen,
    base: u32,
    pool: Vec<u8>,
    initial: Vec<u64>,
    state: Vec<u64>,
}

pub(crate) fn span(pool: &mut Vec<u8>, s: &str) -> u64 {
    let offset = u32::try_from(pool.len()).unwrap();
    pool.extend(s.as_bytes());
    (u64::from(u32::try_from(s.len()).unwrap()) << 32) | u64::from(offset)
}

pub(crate) fn scalar(pool: &mut Vec<u8>, v: &ScalarValue) -> [u64; 2] {
    match v {
        ScalarValue::Number(x) => [0, x.to_bits()],
        ScalarValue::Bool(x) => [1, *x as u64],
        ScalarValue::Str(x) => [2, span(pool, x)],
    }
}
impl ScreenSession {
    pub fn new(compiled: CompiledScreen) -> Self {
        let mut pool = vec![];
        let mut initial = vec![compiled.skeleton_id, 0];
        let names: BTreeMap<_, _> = compiled.slots.iter().map(|(k, i)| (*i, k)).collect();
        for (&i, value) in &compiled.initial_values {
            initial.extend([i as u64, span(&mut pool, names[&i])]);
            initial.extend(scalar(&mut pool, value));
        }
        Self {
            compiled,
            base: u32::try_from(pool.len()).unwrap(),
            pool,
            state: initial.clone(),
            initial,
        }
    }
    pub fn compiled(&self) -> &CompiledScreen {
        &self.compiled
    }
    pub fn skeleton_id(&self) -> u64 {
        self.state[0]
    }
    pub fn seq(&self) -> u64 {
        self.state[1]
    }
    pub fn diff(
        &mut self,
        updates: &[(&str, ScalarValue)],
    ) -> Result<Option<Vec<u8>>, TemplateError> {
        let mark = self.pool.len();
        let mut tape = vec![];
        for (name, val) in updates {
            tape.push(span(&mut self.pool, name));
            tape.extend(scalar(&mut self.pool, val));
        }
        let mut dst = vec![0; 67584];
        let r = ffi::ss_screen_session_diff(&self.pool, &mut self.state, &tape, &mut dst).unwrap();
        let aux = (r >> 32) as usize;
        if r == 0 || r as u32 != 0 {
            self.pool.truncate(mark)
        }
        if r == 0 {
            return Ok(None);
        }
        let (code,message,fix)=match r as u32{
            0=>{let mut compact=vec![0;self.pool.len()];
let n=ffi::ss_session_compact(&self.pool,self.base,&mut self.state,&mut compact).unwrap();
assert_ne!(n,u32::MAX);
compact.truncate(n as usize);self.pool=compact;dst.truncate(aux);return Ok(Some(dst))},
            1=>{
                let name=updates[aux].0;
                ("UNKNOWN_SLOT",format!("unknown slot '{name}' on screen '{}'",self.compiled.screen_id),
                 format_did_you_mean(suggest_closest(name,self.compiled.slots.keys().map(String::as_str))))
            }
            2=>{
                let (name,ScalarValue::Str(s))=&updates[aux] else { unreachable!() };
                ("STRING_TOO_LONG",format!("slot '{name}' value length {} exceeds MAX_STRING_BYTES ({MAX_STRING_BYTES})",s.len()),Some(format!("truncate UTF-8 value to <= {MAX_STRING_BYTES} bytes")))
            }
            3=>("TOO_MANY_PATCHES",format!("update touches {aux} distinct slots, exceeding MAX_SLOT_DELTA_PATCHES ({MAX_SLOT_DELTA_PATCHES})"),Some(format!("split updates into batches of at most {MAX_SLOT_DELTA_PATCHES} distinct slots"))),
            4=>("SEQ_OVERFLOW","screen session sequence reached u64::MAX".into(),Some("mint a fresh ScreenSession / channel epoch".into())),
            _=>("WIRE_LIMIT","SlotDelta failed checked wire encoding: BudgetExceeded".into(),Some("ensure all slot patches obey wire byte and patch ceilings".into()))
        };
        Err(TemplateError { code, message, fix })
    }
    pub fn checkpoint_deltas(&self) -> Result<Vec<Vec<u8>>, TemplateError> {
        let mut bytes = vec![0; self.state.len() * 270 + 32];
        let status = ffi::ss_screen_session_checkpoint_deltas(
            &self.pool,
            &self.initial,
            &self.state,
            &mut bytes,
        )
        .unwrap();
        if status as u32 != 0 {
            return Err(TemplateError {
                code: "WIRE_LIMIT",
                message: "checkpoint chunk failed encoding: BudgetExceeded".into(),
                fix: None,
            });
        }
        let mut output = vec![];
        let mut data = &bytes[..(status >> 32) as usize];
        while !data.is_empty() {
            let n = u32::from_le_bytes(data[..4].try_into().unwrap()) as usize;
            output.push(data[4..4 + n].to_vec());
            data = &data[4 + n..];
        }
        Ok(output)
    }
}
