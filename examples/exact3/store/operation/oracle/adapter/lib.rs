#[allow(unsafe_code)]
mod bindings {
    include!(concat!(env!("S"), "/integration/operation.rs"));
}
use bindings::ffi;

// Borrowed Rust strings can occupy separate allocations. Preserve the
// correspondence to the original loans when returning keys and changes.
// The fixed transport covers the MCP frame and maximum operation together.
struct Loans<'a> {
    buf: Buffer<u8, 98304>,
    refs: Buffer<(usize, &'a str), 192>,
    form: &'a [u8],
}
impl<'a> Loans<'a> {
    fn pack(&mut self, v: Value<'a>) -> [u64; 2] {
        match v {
            Value::Int(i) => [2, i as u64],
            Value::Bool(b) => [3, b as u64],
            Value::Text(s) => {
                let p = self.buf.len;
                // Check the complete range before copying or packing either half.
                checked_end(p, s.len());
                self.refs.extend(&[(p, s)]);
                self.buf.extend(s.as_bytes());
                [1, p as u64 | ((s.len() as u64) << 32)]
            }
        }
    }
    fn unpack(&self, w: &[u64]) -> Value<'a> {
        match w[0] {
            1 => {
                let p = w[1] as u32 as usize;
                let n = (w[1] >> 32) as usize;
                if p < self.form.len() {
                    Value::Text(core::str::from_utf8(&self.form[p..p + n]).unwrap())
                } else {
                    Value::Text(
                        self.refs
                            .slice()
                            .iter()
                            .find(|(offset, s)| *offset == p && s.len() == n)
                            .unwrap()
                            .1,
                    )
                }
            }
            2 => Value::Int(w[1] as i64),
            3 => Value::Bool(w[1] != 0),
            _ => unreachable!(),
        }
    }
}

struct Probe {
    progress: [u32; 4],
    entry: [u64; 9],
    id: u32,
    status: u64,
}

fn verdict(w: &[u64]) -> Option<Verdict> {
    Some(match w[0] {
        0 => Verdict::Changed,
        1 => Verdict::Unchanged,
        2 => Verdict::Refused(w[1] as u8),
        3 => Verdict::NotHeld,
        4 => Verdict::Arguments,
        5 => Verdict::Stored {
            slot: w[1] as u8,
            field: w[2] as u32,
        },
        6 => Verdict::Fault,
        7 => return None,
        _ => unreachable!(),
    })
}

fn request<'a, R: Reads<'a>>(
    form: &Form<'a>,
    args: &[Value<'a>],
    reads: &R,
    out: &mut Evaluation<'a, R::Row>,
    policy: &[u64],
    expected: Option<CommitReceipt>,
    mut probe: Option<&mut Probe>,
) -> Result<([u64; 452], CommitReceipt), R::Error> {
    let mut text = Loans {
        buf: Buffer::new(0),
        refs: Buffer::new((0, "")),
        form: form.bytes(),
    };
    let size = checked_end(0, form.bytes().len());
    text.buf.extend(form.bytes());
    let mut arguments = Buffer::<u64, 384>::new(0);
    for &v in args {
        arguments.extend(&text.pack(v));
    }
    let mut w = [0; 452];
    let mut hash = [0; 32];
    let mut replies = [0; 320];
    let mut n = 0;
    let mut failure = None;
    let approval = expected.as_ref().map_or(&[][..], |x| &x.0[..]);
    loop {
        let status = if let Some(catalog) = probe.as_deref_mut() {
            let descriptor = [
                catalog.id as u64,
                0,
                size as u64,
                0,
                arguments.len as u64,
                0,
                n as u64,
            ];
            catalog.status = ffi::op_probe(
                true,
                text.buf.slice(),
                &descriptor,
                arguments.slice(),
                &replies[..n],
                policy,
                &mut w,
                &mut catalog.entry,
                &mut hash,
                &mut catalog.progress,
            )
            .unwrap();
            catalog.status
        } else {
            ffi::op_call(
                text.buf.slice(),
                size,
                form.count as u32,
                &form.cache,
                arguments.slice(),
                &replies[..n],
                policy,
                approval,
                &mut w,
                &mut hash,
            )
            .unwrap()
        };
        match status {
            22 => {
                let slot = w[16] as usize;
                let read = &mut out.reads[slot];
                let x = 32 + 12 * slot;
                read.collection = w[x] as u16;
                read.arity = w[x + 1] as usize;
                for i in 0..read.arity {
                    read.key[i] = text.unpack(&w[x + 4 + 2 * i..]);
                }
                replies[n] = match reads.key(read.collection, read.terms()) {
                    Ok(found) => {
                        read.found = found;
                        match found {
                            Held::NotHeld => 0,
                            Held::Yes(None) => 1,
                            Held::Yes(Some(_)) => 2,
                        }
                    }
                    Err(e) => {
                        failure = Some(e);
                        3
                    }
                };
                replies[n + 1] = slot as u64;
            }
            23 => {
                let Held::Yes(Some(row)) = out.reads[w[16] as usize].found else {
                    unreachable!()
                };
                let pair = reads
                    .field(row, w[17] as u32)
                    .map_or([0, 0], |v| text.pack(v));
                replies[n..n + 2].copy_from_slice(&pair);
            }
            0 | 21 | 24 => break,
            _ => panic!("unexpected K status {status}"),
        }
        n += 2;
    }
    out.verdict = verdict(&w);
    out.read_count = w[3] as usize;
    out.group_count = w[4] as usize;
    out.proposal_count = w[5] as usize;
    #[cfg(test)]
    {
        out.steps = w[6] as usize;
    }
    for g in 0..out.group_count {
        out.groups[g] = w[128 + g] as usize;
    }
    for i in 0..out.proposal_count {
        let x = 136 + 4 * i;
        out.proposals[i] = Proposal {
            group: w[x] as usize,
            field: w[x + 1] as u32,
            value: text.unpack(&w[x + 2..]),
        };
    }
    if let Some(e) = failure {
        return Err(e);
    }
    Ok((w, CommitReceipt(hash)))
}
pub fn evaluate<'a, R: Reads<'a>>(
    form: &Form<'a>,
    arguments: &[Value<'a>],
    reads: &R,
    out: &mut Evaluation<'a, R::Row>,
) -> Result<Verdict, R::Error> {
    request(form, arguments, reads, out, &[0; 7], None, None)?;
    Ok(out.verdict.unwrap())
}
