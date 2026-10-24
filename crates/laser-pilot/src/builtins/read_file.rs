//! @ref LLP 0007#build-8-streaming-input--2026-10-24 — P67: resources share the existing cleanup discipline
use super::{arg, filesystem::io_error, resource};
use crate::{
    fault::{RuntimeResult, Trap},
    value::*,
    world::World,
};
use std::io::{BufRead, BufReader, Read};

pub(crate) struct Input {
    pub cap: CapRef,
    pub reader: BufReader<Box<dyn Read + Send>>,
}

pub(super) fn open(
    world: &mut World,
    task: TaskId,
    cap: CapRef,
    reader: impl Read + Send + 'static,
) -> Value {
    let def = world.type_def("ReadFile", laser_sema::DefId(u32::MAX - 42));
    let r = world.open_resource(task, def, vec![], false);
    world.read_files.insert(
        r,
        Input {
            cap,
            reader: BufReader::with_capacity(8192, Box::new(reader)),
        },
    );
    Value::Resource(r)
}

pub(super) fn invoke(
    world: &mut World,
    task: TaskId,
    name: &str,
    args: &mut [Value],
) -> RuntimeResult<Value> {
    let r = resource(arg(args, 0)?)?;
    let cap = world
        .read_files
        .get(&r)
        .ok_or_else(|| Trap::new("E_USE_AFTER_MOVE", "ReadFile is closed"))?
        .cap;
    world.effect(
        task,
        cap,
        name,
        if name == "read_file.read_line_into" {
            &[]
        } else {
            &args[1..]
        },
    );
    let input = world.read_files.get_mut(&r).unwrap();
    let result = if name == "read_file.read_line_into" {
        let Value::List(buf) = &mut args[1] else {
            return Err(Trap::type_error("List<u8>"));
        };
        line_into(&mut input.reader, &mut **buf).map(Value::Bool)
    } else if name == "read_file.read_line" {
        let mut out: Vec<u8> = vec![];
        line_into(&mut input.reader, &mut out).map(|some| {
            if some {
                Value::some(Value::Bytes(out.into()))
            } else {
                Value::none()
            }
        })
    } else {
        let max = arg(args, 1)?.as_int()? as u64;
        let mut bytes = vec![];
        (&mut input.reader)
            .take(max)
            .read_to_end(&mut bytes)
            .map(|_| Value::Bytes(bytes.into()))
            .map_err(io_error)
    };
    Ok(match result {
        Ok(v) => Value::ok(v),
        Err(e) => Value::err(e),
    })
}

trait LineBuffer {
    fn len(&self) -> usize;
    fn clear(&mut self);
    fn append(&mut self, chunk: &[u8]);
}
impl LineBuffer for Vec<u8> {
    fn len(&self) -> usize {
        self.len()
    }
    fn clear(&mut self) {
        self.clear();
    }
    fn append(&mut self, chunk: &[u8]) {
        self.extend_from_slice(chunk);
    }
}
impl LineBuffer for Vec<Value> {
    fn len(&self) -> usize {
        self.len()
    }
    fn clear(&mut self) {
        self.clear();
    }
    fn append(&mut self, chunk: &[u8]) {
        self.extend(chunk.iter().map(|b| Value::Int {
            kind: laser_sema::types::IntKind::U8,
            value: *b as i128,
        }));
    }
}
fn line_into(reader: &mut impl BufRead, out: &mut impl LineBuffer) -> Result<bool, Value> {
    out.clear();
    let result = (|| {
        let mut overflow = false;
        loop {
            let chunk = reader.fill_buf().map_err(io_error)?;
            if chunk.is_empty() {
                return if overflow {
                    Err(too_long())
                } else {
                    Ok(out.len() != 0)
                };
            }
            let end = chunk.iter().position(|b| *b == b'\n');
            let n = end.unwrap_or(chunk.len());
            if n > 1_048_576 - out.len() {
                overflow = true;
            }
            if !overflow {
                out.append(&chunk[..n]);
            }
            reader.consume(n + usize::from(end.is_some()));
            if end.is_some() {
                return if overflow { Err(too_long()) } else { Ok(true) };
            }
        }
    })();
    if result.is_err() {
        out.clear();
    }
    result
}
fn too_long() -> Value {
    Value::Enum {
        def: FS_ERROR,
        variant: 5,
        payload: vec![Value::string("line exceeds 1048576 bytes")],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zero_read_after_error_and_reusable_storage() {
        struct Broken;
        impl Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
                Err(std::io::Error::other("probe"))
            }
        }
        let mut world = World::default();
        world.fresh_caps(true);
        let cap = CapRef {
            set: 0,
            kind: CapKind::Fs,
        };
        let file = open(&mut world, 0, cap, Broken);
        assert!(
            invoke(
                &mut world,
                0,
                "read_file.read",
                &mut [file.clone(), Value::size(1)]
            )
            .unwrap()
            .is_err()
        );
        assert_eq!(
            invoke(&mut world, 0, "read_file.read", &mut [file, Value::size(0)]).unwrap(),
            Value::ok(Value::Bytes(vec![].into()))
        );
        let file = open(&mut world, 0, cap, std::io::Cursor::new(b"x\nx\nx\n"));
        let mut args = [file, Value::List(Vec::with_capacity(8).into())];
        let trace_start = world.trace.records.len();
        let mut ptr: *const Value = std::ptr::null();
        for _ in 0..3 {
            assert_eq!(
                invoke(&mut world, 0, "read_file.read_line_into", &mut args).unwrap(),
                Value::ok(Value::Bool(true))
            );
            let Value::List(buf) = &args[1] else { panic!() };
            if ptr.is_null() {
                ptr = buf.as_ptr();
            } else {
                assert_eq!(ptr, buf.as_ptr());
            }
        }
        assert_eq!(
            invoke(&mut world, 0, "read_file.read_line_into", &mut args).unwrap(),
            Value::ok(Value::Bool(false))
        );
        // The guide explicitly documents this retained per-call history.
        assert_eq!(world.trace.records.len() - trace_start, 4);
    }
}
