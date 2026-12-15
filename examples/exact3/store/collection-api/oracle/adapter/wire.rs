use crate::{
    require,
    transport::{read_typed, write_typed},
    Descriptor, Invalid,
};

pub fn encode<T: Record>(schema: &Descriptor<'_>, record: &T) -> Result<Vec<u8>, Invalid> {
    let mut phase = 0;
    let mut header = [0; 2];
    let mut out = Vec::new();
    loop {
        phase = ca_boundary::ffi::ca_envelope(true, true, phase, T::TAG.into(), &[], &mut header)
            .unwrap();
        match phase {
            0 => return Ok(out),
            1 => record.validate(schema)?,
            2 => {
                out.extend(header);
                record.write(&mut out)?;
            }
            code => crate::status(code - 100)?,
        }
    }
}

pub fn decode<T: Record>(schema: &Descriptor<'_>, bytes: &[u8]) -> Result<T, Invalid> {
    receive(Some(schema), bytes)
}
pub fn decode_structure<T: Record>(bytes: &[u8]) -> Result<T, Invalid> {
    receive(None, bytes)
}
fn receive<T: Record>(schema: Option<&Descriptor<'_>>, mut bytes: &[u8]) -> Result<T, Invalid> {
    let mut phase = 0;
    let mut value: Option<T> = None;
    loop {
        phase = ca_boundary::ffi::ca_envelope(
            false,
            schema.is_some(),
            phase,
            T::TAG.into(),
            bytes,
            &mut [],
        )
        .map_err(|_| Invalid::Length)?;
        match phase {
            0 => return Ok(value.unwrap()),
            1 => value.as_ref().unwrap().validate(schema.unwrap())?,
            3 => {
                bytes = &bytes[2..];
                value = Some(T::read(&mut bytes)?);
            }
            code => crate::status(code - 100)?,
        }
    }
}
macro_rules! fixed {
    ($t:ty,$kind:literal,$bits:expr,$lift:expr) => {
        impl Wire for $t {
            fn read(input: &mut &[u8]) -> Result<Self, Invalid> {
                let mut h = [0; 8];
                let v = ca_boundary::ffi::ca_wire_read($kind, input, &mut h)
                    .map_err(|_| Invalid::Length)?;
                *input = &input[h[2] as usize..];
                crate::status(h[1] as u32)?;
                Ok(($lift)(v))
            }
            fn write(&self, out: &mut Vec<u8>) -> Result<(), Invalid> {
                let mut dst = [0; 8];
                let status =
                    ca_boundary::ffi::ca_wire_write($kind, &[], ($bits)(*self), &mut dst).unwrap();
                crate::status(status as u32)?;
                out.extend_from_slice(&dst[..(status >> 32) as usize]);
                Ok(())
            }
        }
    };
}
fixed!(u8, 37, u64::from, |x| x as u8);
fixed!(u32, 38, u64::from, |x| x as u32);
fixed!(u64, 39, std::convert::identity, std::convert::identity);
fixed!(i64, 39, |x| x as u64, |x| x as i64);
fixed!(f64, 40, f64::to_bits, f64::from_bits);
fixed!(bool, 41, u64::from, |x| x != 0);

impl Wire for String {
    fn read(input: &mut &[u8]) -> Result<Self, Invalid> {
        read_typed(input, 42)
    }
    fn write(&self, out: &mut Vec<u8>) -> Result<(), Invalid> {
        require(sequence(0, self.len(), 0, 1) != 0, Invalid::Length)?;
        write_typed(out, self, 42)
    }
}
fn sequence(op: u32, count: usize, remaining: usize, size: usize) -> usize {
    ca_boundary::ffi::ca_sequence(op, count as u64, remaining as u64, size as u64).unwrap() as usize
}
impl<T: Wire> Wire for Vec<T> {
    fn read(input: &mut &[u8]) -> Result<Self, Invalid> {
        let n = u32::read(input)? as usize;
        require(sequence(1, n, input.len(), 0) != 0, Invalid::Length)?;
        let mut items = Vec::new();
        for i in 0..n {
            let item = T::read(input)?;
            if i == 0 {
                items = Vec::with_capacity(sequence(2, n, input.len(), size_of::<T>()));
            }
            items.push(item);
        }
        Ok(items)
    }
    fn write(&self, out: &mut Vec<u8>) -> Result<(), Invalid> {
        require(sequence(0, self.len(), 0, 0) != 0, Invalid::Length)?;
        u32::try_from(self.len())
            .map_err(|_| Invalid::Length)?
            .write(out)?;
        for v in self {
            v.write(out)?;
        }
        Ok(())
    }
}
impl<T: Wire> Wire for Option<T> {
    fn read(input: &mut &[u8]) -> Result<Self, Invalid> {
        bool::read(input)?.then(|| T::read(input)).transpose()
    }
    fn write(&self, out: &mut Vec<u8>) -> Result<(), Invalid> {
        self.is_some().write(out)?;
        if let Some(v) = self {
            v.write(out)?;
        }
        Ok(())
    }
}
