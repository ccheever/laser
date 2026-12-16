// The graph remains the owner of publication. Offer the K writer a
// synchronous snapshot of root and parameter scalars. Other entries carry tag 2.
#[cfg(not(exact_core_no_std))]
pub(super) fn scalar_action(
    plan: &super::Plan,
    state: &super::State,
    id: super::ActionsId,
    params: &[super::Value],
    writes: &mut Vec<(super::SlotsId, super::Value)>,
) -> bool {
    use super::{SlotsId, Value};
    let action = &plan.actions[id.0 as usize];
    fn project(value: &Value) -> (u8,u64) {
        match value {
            Value::Number(n) => (0,n.to_bits()),
            Value::Bool(v) => (1,u64::from(*v)),
            _ => (2,0),
        }
    }
    let n = plan.slots.len();
    let writes_len = action.writes.len as usize;
    if !native::ffi::cp_session_projection(n as u64, params.len() as u64, writes_len as u64).unwrap() {
        return false;
    }
    let mut tags = vec![0u8;n+params.len()];
    let mut initial = vec![0u64;n];
    let mut args = vec![0u64;params.len()+writes_len];
    for (i, bits) in initial[..n].iter_mut().enumerate() {
        let slot = &state.graph.slots[i];
        (tags[i], *bits) = if slot.cell.is_none() { (2,0) } else { project(&slot.value) };
    }
    if !state.pending_direct_slots.is_empty() {
        let port = state.session_port.as_ref().unwrap();
        if !port.overrides(state, n, true, |i, value| {
            if state.graph.slots[i].cell.is_none() { return false; }
            (tags[i], initial[i]) = project(value);
            true
        }) { return false; }
    }
    for (i, value) in params.iter().enumerate() {
        (tags[n+i], args[i]) = project(value);
    }
    let used = params.len() + action.writes.len as usize;
    state.session_port.as_ref().unwrap().declaration_page(id, &mut args[params.len()..used]);
    let mut msg = [
        id.0.into(),
        plan.actions.len() as u64,
        action.params.len.into(),
        params.len() as u64,
        0,
    ];
    let mut stores = [0u64; 768];
    let status = native::ffi::cp_session_projected(
        plan.code(action.body), &tags, &initial, &args, &mut msg, &mut stores,
    ).unwrap();
    let mixed = msg[4]!=0;
    if status != 0 {
        return false;
    }
    let port = state.session_port.as_ref().unwrap();
    for row in stores[..msg[0] as usize * 3].chunks_exact(3) {
        let slot = SlotsId(row[0] as u32);
        let value = match row[0] >> 32 {
            0 => Value::Number(f64::from_bits(row[1])),
            1 => Value::Bool(row[1] != 0),
            t => panic!("scalar tag {t}"),
        };
        writes.push((slot, value));
        port.store_pc(slot, row[2]);
    }
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
        if mixed {
            std::eprintln!("K scalar {} stores {:?}", id.0, &stores[..msg[0] as usize * 3]);
        } else {
            std::eprintln!("K action {} stores {}", id.0, msg[0]);
        }
    }
    true
}

// K retains primitives and live plan values. It controls the position and lifetime
// of each loan in the public view.
#[cfg(not(exact_core_no_std))]
impl Port {
    pub(super) fn set_direct(&self, writes: &[(super::SlotsId,super::Value)],
                             state: Option<&mut super::State>) {
        use super::Value;
        let mut bytes=Vec::new();
        let mut pairs=Vec::with_capacity(writes.len()*2);
        for (slot,value) in writes {
            let (kind, bits) = match value {
                Value::Number(x) => (1u64, x.to_bits()),
                Value::Bool(v) => (2, u64::from(*v)),
                Value::Unit => (3, 0),
                Value::Option(None) => (4, 0),
                _ => {
                    let start=bytes.len();
                    assert!(pack_nodes(Loan::Node(value), &mut bytes, u32::MAX as usize-start, true));
                    (5,(bytes.len()-start) as u64)
                }
            };
            pairs.extend([(kind<<32)|u64::from(slot.0),bits]);
        }
        let mut msg=vec![0;writes.len()+1];
        assert_eq!(self.0.borrow_mut().send(0,229,&bytes,&pairs,&mut msg).unwrap(),0);
        let trace=std::env::var_os("CP_TRACE_NUMBERS").is_some();
        let mut state=state;
        for (i,&update) in msg[1..1+msg[0] as usize].iter().enumerate() {
            let pending=&mut state.as_mut().unwrap().pending_direct_slots;
            let at=update as u32 as usize;
            if trace { std::eprintln!("K direct {} at {at}",writes[i].0.0); }
            let view=core::cell::OnceCell::new();
            match update>>32 {
                1=>{assert_eq!(at,pending.len()); pending.push(view);}
                0=>pending[at]=view,
                _=>unreachable!(),
            }
        }
    }

    fn pending_payload(&self, id: u32, borrow: bool) -> super::Value {
        let mut words=vec![0u64;10];
        loop {
            words[0]=id.into();
            assert_eq!(self.0.borrow_mut().send(0,119,&[],&[],&mut words).unwrap(),0);
            let len=words[0] as usize;
            assert!(len>0 && len<=u32::MAX as usize);
            if len>(words.len()-1)*8 {
                words.resize(1+len.div_ceil(8),0);
                continue;
            }
            let bytes=words[1..].iter().flat_map(|x|x.to_le_bytes()).take(len).collect::<Vec<_>>();
            if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
                let purpose=if borrow {"borrowed"} else {"payload"};
                std::eprintln!("K {purpose} {id} {bytes:?}");
            }
            return runtime_view(&bytes);
        }
    }

    // K returns primitives with their exact bits, including signed zero.
    pub(super) fn prepend_direct(
        &self, view: &[core::cell::OnceCell<super::Value>], writes: &mut Vec<(super::SlotsId, super::Value)>,
    ) {
        use super::{SlotsId, Value};
        if view.is_empty() { return; }
        let mut words = vec![0; 1 + view.len()*2];
        assert_eq!(self.0.borrow_mut().send(0, 117, &[], &[], &mut words).unwrap(), 0);
        assert_eq!(words[0], view.len() as u64);
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K prefix {words:?}");
        }
        let mut merged = Vec::with_capacity(view.len() + writes.len());
        for row in words[1..].chunks_exact(2) {
            let v = match row[0]>>32 {
                0 => unreachable!(),
                1 => Value::Number(f64::from_bits(row[1])),
                2 => Value::Bool(row[1] != 0),
                3 => Value::Unit,
                4 => Value::Option(None),
                5 => self.pending_payload(row[0] as u32, false),
                _ => unreachable!(),
            };
            merged.push((SlotsId(row[0] as u32), v));
        }
        merged.append(writes);
        *writes = merged;
    }

    pub(super) fn direct<'a>(
        &self,
        id: super::SlotsId,
        values: &'a [core::cell::OnceCell<super::Value>],
    ) -> Option<&'a super::Value> {
        let mut msg = [0; 10];
        msg[0] = id.0.into();
        assert_eq!(self.call(31, &mut msg), 0);
        if msg[0] == 0 {
            return None;
        }
        use super::Value;
        let view=&values[msg[2] as usize];
        Some(view.get_or_init(|| match msg[3] {
            1 => Value::Number(f64::from_bits(msg[1])),
            2 => Value::Bool(msg[1] != 0),
            3 => Value::Unit,
            4 => Value::Option(None),
            5 => self.pending_payload(id.0, true),
            _ => unreachable!("missing pending value"),
        }))
    }
}

impl Port {
    fn overrides(
        &self, state: &super::State, size: usize, strict: bool,
        mut load: impl FnMut(usize, &super::Value) -> bool,
    ) -> bool {
        let mut next = 0;
        loop {
            let mut msg = [0; 10];
            msg[..3].copy_from_slice(&[next, size as u64, strict as u64]);
            if self.call(94, &mut msg) != 0 { return false; }
            let rows = &msg[2..2 + msg[1] as usize];
            if !strict && std::env::var_os("CP_TRACE_NUMBERS").is_some() {
                std::eprintln!("K snapshot {} {} {:?}", next, msg[0], rows);
            }
            for &row in rows {
                let id = (row >> 32) as u32;
                let value = self.direct(super::SlotsId(id), &state.pending_direct_slots).unwrap();
                assert!(core::ptr::eq(value, state.pending_direct_slots[row as u32 as usize].get().unwrap()));
                if !load(id as usize, value) { return false; }
            }
            if msg[0] == u64::MAX { return true; }
            assert!(msg[0] > next);
            next = msg[0];
        }
    }

    pub(super) fn marked_snapshot(&self, state: &super::State, values: &mut [super::Value]) {
        assert!(self.overrides(state, values.len(), false, |i, value| {
            values[i] = value.clone();
            true
        }));
    }
}

// Expose only the node requested by K. A command's argument slice
// lends a list root without cloning all its children.
#[derive(Clone, Copy)]
enum Loan<'a> {
    Node(&'a super::Value),
    Arguments(&'a [super::Value]),
    Literal(&'a str),
}

pub(super) fn live_bytes(value:&super::Value)->Vec<u8> {
    let mut bytes=Vec::new();
    assert!(pack_nodes(Loan::Node(value), &mut bytes, u32::MAX as usize, true));
    bytes
}

fn pack_loan(loan:Loan<'_>, dst:&mut Vec<u8>, limit:usize) -> bool {
    pack_nodes(loan, dst, limit, false)
}

// The host supplies typed constructors for K's postorder instructions.
fn runtime_view(bytes:&[u8])->super::Value {
    use super::Value;
    let mut dst=vec![0;32];
    let len=native::ffi::cp_session_runtime_view(bytes,&mut dst).unwrap() as usize;
    assert_ne!(len,0);
    if len>dst.len() {
        dst.resize(len,0);
        assert_eq!(native::ffi::cp_session_runtime_view(bytes,&mut dst).unwrap() as usize,len);
    }
    let mut built=Vec::new();
    for row in dst[..len].chunks_exact(2) {
        let bits=row[1];
        let value=match row[0] {
            1=>Value::Number(f64::from_bits(bits)),
            2=>Value::Bool(bits!=0),
            3=>{
                let at=(bits>>32) as usize;
                Value::str(core::str::from_utf8(&bytes[at..at+bits as u32 as usize]).unwrap())
            }
            4=>Value::Unit,
            5=>Value::NONE,
            6=>Value::some(built.pop().unwrap()),
            7=>Value::list(built.split_off(built.len()-bits as usize)),
            8=>Value::record(built.split_off(built.len()-bits as usize)),
            _=>unreachable!(),
        };
        built.push(value);
    }
    assert_eq!(built.len(),1);
    built.pop().unwrap()
}

fn pack_nodes(mut loan:Loan<'_>, dst:&mut Vec<u8>, limit:usize, live:bool) -> bool {
    use super::Value;
    // Keep ordinary trees on the stack. A deeper live loan
    // grows only when the writer requests another parent frame.
    let mut inline=[None;66];
    let mut walk=[0u64;69];
    let mut grown:Option<(Vec<Option<Loan<'_>>>,Vec<u64>)>=None;
    let start=dst.len();
    let mut space=limit.min(64);
    dst.resize(start+space,0);
    loop {
        let (parents,cursor)=match grown.as_mut() {
            Some((parents,cursor))=>(parents.as_mut_slice(),cursor.as_mut_slice()),
            None if live=>(&mut inline[..],&mut walk[..]),
            None=>(&mut inline[..32],&mut walk[..35]),
        };
        let mut text:&[u8]=&[];
        let (tag,bits)=match loan {
            Loan::Arguments(items)=>(6,items.len() as u64),
            Loan::Literal(s)=>{text=s.as_bytes(); (2,text.len() as u64)},
            Loan::Node(v)=>match v {
                Value::Number(x)=>(0,x.to_bits()),
                Value::Bool(x)=>(1,u64::from(*x)),
                Value::Unit=>(3,0),
                Value::Option(None)=>(4,0),
                Value::Option(Some(_))=>(5,0),
                Value::List(items)=>(6,items.len() as u64),
                Value::Record(items)=>(7,items.len() as u64),
                _=>{text=v.as_str().unwrap().as_bytes(); (2,text.len() as u64)},
            },
        };
        parents[cursor[1] as usize]=Some(loan);
        let last=cursor.len()-1;
        let result=if live {
            native::ffi::cp_session_pack_live(tag,bits,text,&mut dst[start..],cursor)
        } else {
            native::ffi::cp_session_pack_value(tag,bits,text,&mut dst[start..],cursor)
        };
        match result.unwrap() {
            7 if live=>{
                let width=parents.len()*2;
                let mut next=vec![None;width];
                let mut frames=vec![0;width+3];
                next[..parents.len()].copy_from_slice(parents);
                frames[..cursor.len()].copy_from_slice(cursor);
                grown=Some((next,frames));
            }
            0=>{
                dst.truncate(start+cursor[0] as usize);
                return true;
            }
            1=>{
                let index=cursor[2] as usize;
                loan=Loan::Node(match parents[cursor[1] as usize-1].unwrap() {
                    Loan::Arguments(items)=>&items[index],
                    Loan::Node(Value::List(items)|Value::Record(items))=>&items[index],
                    Loan::Node(Value::Option(Some(inner)))=>inner.as_ref(),
                    _=>unreachable!(),
                });
            }
            6 if cursor[last]>space as u64 && cursor[last]<=limit as u64=>{
                space=limit.min(space.saturating_mul(2).max(cursor[last] as usize));
                dst.resize(start+space,0);
            }
            _=>{
                dst.truncate(start);
                return false;
            }
        }
    }
}

pub(super) fn value_action<const DATA:bool>(
    plan:&super::Plan, state:&super::State, id:super::ActionsId,
    params:&[super::Value], scope:&mut super::Image<'_, DATA>,
) -> bool {
    use super::{SlotsId,Value};
    let row=&plan.actions[id.0 as usize];
    let code=plan.code(row.body);
    let mut used=row.writes.len as usize;
    if used>u32::MAX as usize-512 {return false;}
    let mut inline=[0u64;768];
    let mut extended;
    let keys=if used+512<=inline.len() {&mut inline[..]} else {
        extended=vec![0u64;used+512];
        &mut extended[..]
    };
    state.session_port.as_ref().unwrap().declaration_page(id, &mut keys[..used]);
    let mut input=Vec::new();
    let mut stores=[0;768];
    let mut inline_bytes=[0;2310];
    let mut heap=Vec::new();
    let mut large=Vec::new();
    let mut sources:[Option<&Value>;256]=[None;256];
    for attempt in 0..=256 {
        let mut msg=[0;262];
        msg[..6].copy_from_slice(&[id.0 as u64,plan.actions.len() as u64,row.params.len as u64,
                     params.len() as u64,plan.slots.len() as u64,row.writes.len as u64]);
        let space=native::ffi::cp_session_value_space(input.len() as u64).unwrap();
        if space==u32::MAX {return false;}
        let (status,output)=if space==0 {
            let status=native::ffi::cp_session_values(code,&input,&keys[..used],&mut msg,&mut stores,&mut inline_bytes).unwrap();
            (status,&inline_bytes[..])
        } else {
            heap.resize(space as usize,0);
            large.resize(space as usize,0);
            let status=native::ffi::cp_session_value_loan(code,&input,&keys[..used],&mut msg,&mut stores,&mut large,&mut heap).unwrap();
            (status,&large[..])
        };
        if status==15 && attempt<256 {
            let key=msg[0];
            let index=key as u32;
            if key>>32==35 {
                keys[used]=key;
                keys[used+1]=plan.strings.len() as u64;
                used+=2;
                continue;
            }
            if key>>32==13 {
                let Some(ty)=plan.types.get(index as usize) else {return false};
                keys[used]=key;
                keys[used+1]=ty.fields.len.into();
                used+=2;
                continue;
            }
            let loan=match key>>32 {
                2=>{
                    let Some(text)=plan.strings.get(index as usize) else {return false};
                    Loan::Literal(text)
                }
                6=>{
                    let Some(slot)=state.graph.slots.get(index as usize) else {return false};
                    if slot.cell.is_none() {return false;}
                    let v=state.session_port.as_ref().unwrap()
                        .direct(SlotsId(index),&state.pending_direct_slots).unwrap_or(&slot.value);
                    sources[attempt]=Some(v);
                    Loan::Node(v)
                }
                9=>{
                    let Some(param)=params.get(index as usize) else {return false};
                    sources[attempt]=Some(param);
                    Loan::Node(param)
                }
                _=>return false,
            };
            let remaining=i32::MAX as usize-input.len();
            if !pack_loan(loan,&mut input,remaining) {return false;}
            keys[used]=key;
            keys[used+1]=input.len() as u64;
            used+=2;
            continue;
        }
        if status!=0 {return false;}
        let port=state.session_port.as_ref().unwrap();
        let mut begin=0;
        let mut staged=Vec::new();
        let mut emitted=Vec::new();
        for (i,entry) in stores[..3*msg[0] as usize].chunks_exact(3).enumerate() {
            let end=entry[1] as usize;
            let origin=msg[6+i];
            let original=origin.checked_sub(1).and_then(|i|sources[i as usize]);
            let value=if let Some(source)=original {
                // Keep the original Rc children and their row identities.
                source.clone()
            } else {
                let wire=&output[begin..end];
                if !native::ffi::cp_session_restore(wire).unwrap() {return false;}
                runtime_view(wire)
            };
            if entry[0]>>63!=0 {
                let name=(entry[0]>>16) as u32;
                let Value::List(items)=value else {return false;};
                assert_eq!(items.len(),entry[0] as u16 as usize);
                emitted.push((exact_plan::StrId(name),items.iter().cloned().collect(),entry[2] as u32 as usize));
            } else {
                staged.push((SlotsId(entry[0] as u32),value,entry[2]));
            }
            begin=end;
        }
        assert_eq!(begin,msg[1] as usize);
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K value {} {attempt} {} {:?}",id.0,msg[0],&output[..begin]);
        }
        // The real Image performs the same command access check for
        // small and large inputs. No command escapes a refused attempt.
        let prior=scope.commands.len();
        for (name,args,pc) in emitted {
            if super::Scope::command(scope,name,args,pc).is_err() {
                scope.commands.truncate(prior);
                return false;
            }
        }
        for (slot,value,pc) in staged {
            scope.writes.push((slot,value));
            port.store_pc(slot,pc);
        }
        return true;
    }
    false
}
