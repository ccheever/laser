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
    args: &[Value],
) -> RuntimeResult<Value> {
    let r = resource(arg(args, 0)?)?;
    let cap = world
        .read_files
        .get(&r)
        .ok_or_else(|| Trap::new("E_USE_AFTER_MOVE", "ReadFile is closed"))?
        .cap;
    world.effect(task, cap, name, &args[1..]);
    let input = world.read_files.get_mut(&r).unwrap();
    let result = if name == "read_file.read_line" {
        line(&mut input.reader).map(|v| match v {
            Some(v) => Value::some(Value::Bytes(v.into())),
            None => Value::none(),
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

fn line(reader: &mut impl BufRead) -> Result<Option<Vec<u8>>, Value> {
    let mut out = vec![];
    let mut overflow = false;
    loop {
        let chunk = reader.fill_buf().map_err(io_error)?;
        if chunk.is_empty() {
            return if overflow {
                Err(too_long())
            } else if out.is_empty() {
                Ok(None)
            } else {
                Ok(Some(out))
            };
        }
        let end = chunk.iter().position(|b| *b == b'\n');
        let n = end.unwrap_or(chunk.len());
        if n > 1_048_576 - out.len() {
            overflow = true;
        }
        if !overflow {
            out.extend_from_slice(&chunk[..n]);
        }
        reader.consume(n + usize::from(end.is_some()));
        if end.is_some() {
            return if overflow {
                Err(too_long())
            } else {
                Ok(Some(out))
            };
        }
    }
}
fn too_long() -> Value {
    Value::Enum {
        def: FS_ERROR,
        variant: 5,
        payload: vec![Value::string("line exceeds 1048576 bytes")],
    }
}
