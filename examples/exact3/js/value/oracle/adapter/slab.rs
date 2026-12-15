use crate::bridge::*;
use crate::{Shape, k};
use StringOffsetUnit as Unit;
use exact_plan::Value;

impl ColumnKind {
    #[allow(non_upper_case_globals)]
    pub const Number: Self = Self::F64;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlabLayout {
    columns: Vec<SlabColumn>,
    stride: usize,
    options: usize,
    schema: u64,
    spec: Vec<u8>,
}

fn request(op: u32, row: usize, col: usize, spec: &[u8], s: &[u8]) -> Result<Vec<u8>, String> {
    let index = |i| u32::try_from(i).unwrap_or(u32::MAX);
    call(|dst| k::jv_slab(op, index(row), index(col), spec, s, dst).unwrap())
}
fn descriptor(schema: Option<u64>) -> Vec<u8> {
    let mut b = vec![schema.is_some() as u8];
    b.extend(schema.unwrap_or_default().to_le_bytes());
    b
}
impl SlabLayout {
    pub fn compile(ty: &Shape) -> Result<Self, String> {
        Self::recv(request(0, 0, 0, &shape(ty), &[])?)
    }
    pub fn with_schema(id: u64, f: Vec<(String, ColumnKind, bool)>) -> Result<Self, String> {
        Self::from_fields(Some(id), f)
    }
    pub fn from_fields(
        id: Option<u64>,
        fields: Vec<(String, ColumnKind, bool)>,
    ) -> Result<Self, String> {
        let mut b = descriptor(id);
        for (name, kind, null) in fields {
            b.extend([kind as u8, null as u8]);
            blob(&mut b, name.as_bytes());
        }
        Self::recv(request(1, 0, 0, &b, &[])?)
    }
    fn recv(b: Vec<u8>) -> Result<Self, String> {
        let mut s = &b[..];
        let schema = long(&mut s);
        let stride = word(&mut s);
        let options = word(&mut s);
        let mut spec = descriptor(Some(schema));
        let mut columns = vec![];
        while !s.is_empty() {
            let byte_offset = word(&mut s);
            let fields = s;
            let kind = match take(&mut s, 1)[0] {
                1 => ColumnKind::F64,
                2 => ColumnKind::I64,
                3 => ColumnKind::U32,
                4 => ColumnKind::Bool,
                5 => ColumnKind::String,
                6 => ColumnKind::Unit,
                _ => unreachable!(),
            };
            let nullable = take(&mut s, 1)[0] != 0;
            let name = String::from_utf8(bytes(&mut s).to_vec()).unwrap();
            spec.extend(&fields[..fields.len() - s.len()]);
            columns.push(SlabColumn {
                name,
                kind,
                nullable,
                byte_offset,
            });
        }
        Ok(Self {
            schema,
            stride,
            options,
            spec,
            columns,
        })
    }
    pub fn columns(&self) -> &[SlabColumn] {
        &self.columns
    }
    pub fn row_stride(&self) -> usize {
        self.stride
    }
    pub fn opt_count(&self) -> usize {
        self.options
    }
    pub fn schema_hash(&self) -> u64 {
        self.schema
    }
    pub fn schema_id(&self) -> u64 {
        self.schema
    }
    pub fn has_null_mask(&self) -> bool {
        self.options != 0
    }
}

pub fn encode_rows(rows: &[Value], l: &SlabLayout, u: Unit) -> Result<Vec<u8>, String> {
    encode_rows_with_meta(rows, None, 0, l, u)
}
pub fn encode_rows_into(
    rows: &[Value],
    l: &SlabLayout,
    u: Unit,
    out: &mut Vec<u8>,
) -> Result<(), String> {
    encode_rows_into_with_meta(rows, None, 0, l, u, out)
}
pub fn encode_rows_into_with_meta(
    rows: &[Value],
    dir: Option<&[RowMeta]>,
    id: u64,
    l: &SlabLayout,
    u: Unit,
    out: &mut Vec<u8>,
) -> Result<(), String> {
    let b = encode_rows_with_meta(rows, dir, id, l, u)?;
    out.clear();
    out.extend(b);
    Ok(())
}
pub fn encode_rows_with_meta(
    rows: &[Value],
    dir: Option<&[RowMeta]>,
    id: u64,
    l: &SlabLayout,
    u: Unit,
) -> Result<Vec<u8>, String> {
    let stride = u32::try_from(l.stride).map_err(|_| "TypedSlab section exceeds u32")?;
    call(|dst| {
        k::jv_extent(
            rows.len() as u64,
            dir.map_or(0, <[RowMeta]>::len) as u64,
            dir.is_some(),
            stride,
            dst,
        )
        .unwrap()
    })?;
    let mut s = vec![(u == Unit::Utf16CodeUnits) as u8];
    s.extend(id.to_le_bytes());
    put(&mut s, rows.len());
    put(&mut s, dir.map_or(u32::MAX as usize, <[RowMeta]>::len));
    for m in dir.unwrap_or_default() {
        s.extend(m.key_hash.to_le_bytes());
        s.extend(m.row_rev.to_le_bytes());
        s.extend(m.flags.to_le_bytes());
    }
    for v in rows {
        s.extend(v.to_bytes());
    }
    request(2, 0, 0, &l.spec, &s)
}

pub struct SlabView<'a> {
    b: &'a [u8],
    l: &'a SlabLayout,
    count: usize,
    flags: u32,
    units: u32,
    id: u64,
    unit: Unit,
    table: Vec<u32>,
}
impl<'a> SlabView<'a> {
    pub fn open(b: &'a [u8], l: &'a SlabLayout) -> Result<Self, String> {
        let mut table = Vec::new();
        let mut buf = call(|dst| k::jv_open_loan(&l.spec, b, &mut table, dst).unwrap())?;
        let needed = word(&mut &buf[21..]);
        if needed != 0 {
            table.resize(needed, 0);
            buf = call(|dst| k::jv_open_loan(&l.spec, b, &mut table, dst).unwrap())?;
        }
        let mut s = &buf[..];
        Ok(Self {
            table,
            b,
            l,
            id: long(&mut s),
            count: word(&mut s),
            flags: u32::from_le_bytes(take(&mut s, 4).try_into().unwrap()),
            units: u32::from_le_bytes(take(&mut s, 4).try_into().unwrap()),
            unit: if s[0] == 1 {
                Unit::Utf16CodeUnits
            } else {
                Unit::Utf8Bytes
            },
        })
    }
    pub fn len(&self) -> usize {
        self.count
    }
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }
    pub fn uses_utf16_offsets(&self) -> bool {
        self.unit == Unit::Utf16CodeUnits
    }
    pub fn flags(&self) -> u32 {
        self.flags
    }
    pub fn pool_utf16_len(&self) -> u32 {
        self.units
    }
    pub fn string_offset_unit(&self) -> Unit {
        self.unit
    }
    pub fn slab_id(&self) -> u64 {
        self.id
    }
    fn get(&self, op: u32, row: usize, col: usize) -> Result<Vec<u8>, String> {
        let index = |i| u32::try_from(i).unwrap_or(u32::MAX);
        call(|dst| {
            k::jv_read_loan(op, index(row), index(col), &self.l.spec, self.b, &self.table, dst)
                .unwrap()
        })
    }
    pub fn row_meta(&self, r: usize) -> Result<RowMeta, String> {
        let buf = self.get(4, r, 0)?;
        let mut s = &buf[..];
        Ok(RowMeta {
            key_hash: long(&mut s),
            row_rev: long(&mut s),
            flags: u32::from_le_bytes(take(&mut s, 4).try_into().unwrap()),
        })
    }
    pub fn is_null(&self, r: usize, c: usize) -> Result<bool, String> {
        Ok(self.get(5, r, c)?[0] != 0)
    }
    pub fn f64_at(&self, r: usize, c: usize) -> Result<Option<f64>, String> {
        let buf = self.get(6, r, c)?;
        Ok((buf[0] == 0).then(|| f64::from_bits(long(&mut &buf[1..]))))
    }
    pub fn bool_at(&self, r: usize, c: usize) -> Result<Option<bool>, String> {
        let buf = self.get(7, r, c)?;
        Ok((buf[0] == 0).then(|| buf[1] != 0))
    }
    pub fn str_at(&self, r: usize, c: usize) -> Result<Option<&'a str>, String> {
        let buf = self.get(8, r, c)?;
        Ok((buf[0] == 0).then(|| {
            let mut s = &buf[9..];
            let at = word(&mut s);
            std::str::from_utf8(&self.b[at..at + word(&mut s)]).unwrap()
        }))
    }
    pub fn decode_row(&self, r: usize) -> Result<Value, String> {
        Ok(Value::from_bytes(&self.get(9, r, 0)?).unwrap())
    }
    pub fn decode_all(&self) -> Result<Vec<Value>, String> {
        let buf = self.get(10, 0, 0)?;
        let mut s = &buf[..];
        let mut out = vec![];
        while !s.is_empty() {
            out.push(Value::from_bytes(bytes(&mut s)).unwrap());
        }
        Ok(out)
    }
}
pub fn decode_rows(bytes: &[u8], layout: &SlabLayout) -> Result<Vec<Value>, String> {
    SlabView::open(bytes, layout)?.decode_all()
}
