// SQLite file format: https://sqlite.org/fileformat.html
// This reads physical records. SQL defaults, affinities and rowid aliases are
// deliberately left to a SQL layer so the portable core needs no SQL parser.

///|
priv suberror ReadError {
  Invalid(String)
  Unsupported(String)
  Limit(String)
}

///|
priv enum Cell {
  Null
  Integer(Int64)
  Real(Double)
  Text(String)
  Blob(Bytes)
}

///|
priv struct Row {
  rowid : Int64
  values : Array[Cell]
}

///|
priv struct Schema {
  kind : String
  name : String
  table_name : String
  root_page : Int32
  sql : Cell
}

///|
priv struct Database {
  data : Bytes
  page_size : Int32
  usable : Int32
  pages : Int32
  empty_format : Bool
  visited : Array[Bool]
  mut row_count : Int32
  mut cell_count : Int32
}

///|
fn check_range(
  data : Bytes,
  offset : Int32,
  count : Int32,
  end : Int32,
) -> Unit raise ReadError {
  if offset < 0 ||
    count < 0 ||
    end < 0 ||
    end > data.length() ||
    offset > end ||
    count > end - offset {
    raise Invalid("read outside a bounded region")
  }
}

///|
fn byte(data : Bytes, offset : Int32, end : Int32) -> Int32 raise ReadError {
  check_range(data, offset, 1, end)
  data[offset].to_int()
}

///|
fn be16(data : Bytes, offset : Int32, end : Int32) -> Int32 raise ReadError {
  check_range(data, offset, 2, end)
  (data[offset].to_int() << 8) | data[offset + 1].to_int()
}

///|
fn be32(data : Bytes, offset : Int32, end : Int32) -> Int64 raise ReadError {
  check_range(data, offset, 4, end)
  let mut result = 0L
  for i = 0; i < 4; i = i + 1 {
    result = (result << 8) | data[offset + i].to_int().to_int64()
  }
  result
}

///|
fn varint(
  data : Bytes,
  start : Int32,
  end : Int32,
) -> (Int64, Int32) raise ReadError {
  let mut value = 0L
  for i = 0; i < 9; i = i + 1 {
    let b = byte(data, start + i, end)
    if i == 8 {
      return ((value << 8) | b.to_int64(), start + 9)
    }
    value = (value << 7) | (b & 127).to_int64()
    if b < 128 {
      return (value, start + i + 1)
    }
  }
  raise Invalid("unterminated varint")
}

///|
fn bounded_int(
  value : Int64,
  maximum : Int32,
  message : String,
) -> Int32 raise ReadError {
  if value < 0L || value > maximum.to_int64() {
    raise Invalid(message)
  }
  value.to_int()
}

///|
fn Database::page_start(self : Database, page : Int32) -> Int32 raise ReadError {
  if page < 1 || page > self.pages {
    raise Invalid("page number outside database")
  }
  (page - 1) * self.page_size
}

///|
fn Database::claim(self : Database, page : Int32) -> Int32 raise ReadError {
  let start = self.page_start(page)
  if self.visited[page] {
    raise Invalid("page repeated or cyclic page chain")
  }
  self.visited[page] = true
  start
}

///|
fn Database::page_number(
  self : Database,
  offset : Int32,
  end : Int32,
) -> Int32 raise ReadError {
  bounded_int(
    be32(self.data, offset, end),
    self.pages,
    "page number outside database",
  )
}

///|
fn open_database(data : Bytes) -> Database raise ReadError {
  if data.length() > 16 * 1024 * 1024 {
    raise Limit("input exceeds 16 MiB")
  }
  if data.length() < 100 {
    raise Invalid("truncated SQLite header")
  }
  let magic : Bytes = b"SQLite format 3\x00"
  for i = 0; i < 16; i = i + 1 {
    if data[i] != magic[i] {
      raise Invalid("not a SQLite 3 database")
    }
  }
  let size_field = be16(data, 16, 100)
  let page_size = if size_field == 1 { 65536 } else { size_field }
  if page_size < 512 || page_size > 65536 || (page_size & (page_size - 1)) != 0 {
    raise Invalid("invalid SQLite page size")
  }
  if data.length() < page_size || data.length() % page_size != 0 {
    raise Invalid("database length is not a whole number of pages")
  }
  if byte(data, 18, 100) != 1 || byte(data, 19, 100) != 1 {
    raise Unsupported(
      "only rollback-format snapshots (read/write version 1) are supported",
    )
  }
  let usable = page_size - byte(data, 20, 100)
  if usable < 480 {
    raise Invalid("usable page size below 480")
  }
  if byte(data, 21, 100) != 64 ||
    byte(data, 22, 100) != 32 ||
    byte(data, 23, 100) != 32 {
    raise Invalid("invalid payload fractions")
  }
  let format = be32(data, 44, 100)
  if format < 0L || format > 4L {
    raise Unsupported("unsupported schema format")
  }
  let encoding = be32(data, 56, 100)
  if encoding != 1L && !(encoding == 0L && format == 0L) {
    raise Unsupported("only UTF-8 database text is supported")
  }
  for i = 72; i < 92; i = i + 1 {
    if data[i] != 0 {
      raise Invalid("nonzero reserved database header bytes")
    }
  }
  let pages = data.length() / page_size
  let declared = be32(data, 28, 100)
  if declared != 0L &&
    be32(data, 24, 100) == be32(data, 92, 100) &&
    declared != pages.to_int64() {
    raise Invalid("header database size differs from snapshot length")
  }
  {
    data,
    page_size,
    usable,
    pages,
    empty_format: format == 0L || encoding == 0L,
    visited: Array::make(pages + 1, false),
    row_count: 0,
    cell_count: 0,
  }
}

///|
fn Database::payload(
  self : Database,
  offset : Int32,
  size : Int32,
  page_end : Int32,
) -> (Bytes, Int32) raise ReadError {
  // Table-leaf payload distribution follows fileformat.html §1.6. Keeping the
  // exact modulo rule matters at the boundary where overflow is still needed.
  let maximum_local = self.usable - 35
  let minimum_local = (self.usable - 12) * 32 / 255 - 23
  let local_size = if size <= maximum_local {
    size
  } else {
    let candidate = minimum_local + (size - minimum_local) % (self.usable - 4)
    if candidate <= maximum_local {
      candidate
    } else {
      minimum_local
    }
  }
  check_range(self.data, offset, local_size, page_end)
  let result : Array[Byte] = Array::make(size, 0)
  for i = 0; i < local_size; i = i + 1 {
    result[i] = self.data[offset + i]
  }
  if local_size == size {
    return (Bytes::from_array(result[:]), offset + local_size)
  }
  let mut next = self.page_number(offset + local_size, page_end)
  let cell_end = offset + local_size + 4
  let mut copied = local_size
  while copied < size {
    let start = self.claim(next)
    let end = start + self.usable
    next = self.page_number(start, end)
    let count = (size - copied).min(self.usable - 4)
    for i = 0; i < count; i = i + 1 {
      result[copied + i] = self.data[start + 4 + i]
    }
    copied = copied + count
    if copied < size && next == 0 {
      raise Invalid("truncated overflow chain")
    }
  }
  if next != 0 {
    raise Invalid("overflow chain longer than payload")
  }
  (Bytes::from_array(result[:]), cell_end)
}

///|
fn record(data : Bytes) -> Array[Cell] raise ReadError {
  let end = data.length()
  let (header_value, header_start) = varint(data, 0, end)
  let header_end = bounded_int(
    header_value, end, "record header exceeds payload",
  )
  if header_end < header_start {
    raise Invalid("record header shorter than size varint")
  }
  let types : Array[Int32] = []
  let mut cursor = header_start
  while cursor < header_end {
    if types.length() >= 32768 {
      raise Limit("record field count exceeds 32768")
    }
    let (serial, next) = varint(data, cursor, header_end)
    types.push(
      bounded_int(
        serial,
        2 * 1024 * 1024 + 13,
        "serial type exceeds payload limit",
      ),
    )
    cursor = next
  }
  let result : Array[Cell] = []
  cursor = header_end
  for serial in types {
    let width = match serial {
      0 | 8 | 9 => 0
      1 => 1
      2 => 2
      3 => 3
      4 => 4
      5 => 6
      6 | 7 => 8
      10 | 11 => raise Invalid("reserved serial type")
      _ => (serial - 12) / 2
    }
    check_range(data, cursor, width, end)
    let value = match serial {
      0 => Null
      8 => Integer(0L)
      9 => Integer(1L)
      1 | 2 | 3 | 4 | 5 | 6 => {
        let mut n = if data[cursor].to_int() >= 128 { -1L } else { 0L }
        for i = 0; i < width; i = i + 1 {
          n = (n << 8) | data[cursor + i].to_int().to_int64()
        }
        Integer(n)
      }
      7 => {
        let mut bits = 0L
        for i = 0; i < 8; i = i + 1 {
          bits = (bits << 8) | data[cursor + i].to_int().to_int64()
        }
        let n = bits.reinterpret_as_double()
        if n.is_nan() || n.is_inf() {
          raise Unsupported("non-finite REAL cannot be represented by JSON")
        }
        Real(n)
      }
      _ => {
        let bytes = Bytes::makei(width, i => data[cursor + i])
        if serial % 2 == 0 {
          Blob(bytes)
        } else {
          let text = @utf8.decode(bytes[:], ignore_bom=false) catch {
            _ => raise Invalid("malformed UTF-8 text")
          }
          Text(text)
        }
      }
    }
    result.push(value)
    cursor = cursor + width
  }
  if cursor != end {
    raise Invalid("record body does not consume payload")
  }
  result
}

///|
fn mark_region(
  occupied : Array[Bool],
  start : Int32,
  end : Int32,
) -> Unit raise ReadError {
  if start < 0 || end < start || end > occupied.length() {
    raise Invalid("cell or freeblock outside usable page")
  }
  for i = start; i < end; i = i + 1 {
    if occupied[i] {
      raise Invalid("overlapping page regions")
    }
    occupied[i] = true
  }
}

///|
fn Database::table_rows(
  self : Database,
  root : Int32,
) -> Array[Row] raise ReadError {
  let stack : Array[(Int32, Int32)] = [(root, 0)]
  let result : Array[Row] = []
  let mut last_rowid : Int64? = None
  while !stack.is_empty() {
    let (page, depth) = match stack.pop() {
      Some(x) => x
      None => break
    }
    if depth > 64 {
      raise Limit("B-tree depth exceeds 64")
    }
    let start = self.claim(page)
    let end = start + self.usable
    let header = start + (if page == 1 { 100 } else { 0 })
    let kind = byte(self.data, header, end)
    if kind == 2 || kind == 10 {
      raise Unsupported("index B-tree table (WITHOUT ROWID) is unsupported")
    }
    if kind != 5 && kind != 13 {
      raise Invalid("invalid table B-tree page type")
    }
    let header_size = if kind == 5 { 12 } else { 8 }
    let count = be16(self.data, header + 3, end)
    let pointer_start = header + header_size
    check_range(self.data, pointer_start, count * 2, end)
    let content_field = be16(self.data, header + 5, end)
    let content = if content_field == 0 { 65536 } else { content_field }
    let pointer_end = pointer_start + count * 2
    if content < pointer_end - start || content > self.usable {
      raise Invalid("invalid cell content boundary")
    }
    if byte(self.data, header + 7, end) > 60 {
      raise Invalid("too many fragmented bytes")
    }
    let occupied = Array::make(self.usable, false)
    mark_region(occupied, 0, pointer_end - start)
    let children : Array[Int32] = []
    let mut previous_key : Int64? = None
    for i = 0; i < count; i = i + 1 {
      let relative = be16(self.data, pointer_start + i * 2, end)
      if relative < content {
        raise Invalid("cell pointer outside content area")
      }
      let cell = start + relative
      if kind == 5 {
        let child = self.page_number(cell, end)
        let (key, next) = varint(self.data, cell + 4, end)
        if previous_key is Some(previous) && key <= previous {
          raise Invalid("interior keys are not increasing")
        }
        previous_key = Some(key)
        mark_region(occupied, relative, next - start)
        children.push(child)
      } else {
        let (payload_size, after_size) = varint(self.data, cell, end)
        if payload_size < 0L {
          raise Invalid("negative payload size")
        }
        if payload_size > 1024L * 1024L {
          raise Limit("record payload exceeds 1 MiB")
        }
        let (rowid, after_key) = varint(self.data, after_size, end)
        if last_rowid is Some(previous) && rowid <= previous {
          raise Invalid("table rowids are not increasing")
        }
        last_rowid = Some(rowid)
        let (payload, next) = self.payload(
          after_key,
          payload_size.to_int(),
          end,
        )
        mark_region(occupied, relative, next - start)
        self.row_count = self.row_count + 1
        if self.row_count > 100000 {
          raise Limit("total row count exceeds 100000")
        }
        let values = record(payload)
        self.cell_count = self.cell_count + values.length()
        if self.cell_count > 500000 {
          raise Limit("total field count exceeds 500000")
        }
        result.push({ rowid, values, })
      }
    }
    let mut free = be16(self.data, header + 1, end)
    while free != 0 {
      if free < content {
        raise Invalid("freeblock outside content area")
      }
      let next = be16(self.data, start + free, end)
      let size = be16(self.data, start + free + 2, end)
      if size < 4 {
        raise Invalid("freeblock shorter than header")
      }
      mark_region(occupied, free, free + size)
      if next != 0 && next <= free + size {
        raise Invalid("freeblocks unordered or adjacent")
      }
      free = next
    }
    if kind == 5 {
      children.push(self.page_number(header + 8, end))
      for i = children.length() - 1; i >= 0; i = i - 1 {
        stack.push((children[i], depth + 1))
      }
    }
  }
  result
}

///|
fn schema_text(cell : Cell) -> String raise ReadError {
  match cell {
    Text(value) => value
    _ => raise Invalid("schema text field is not TEXT")
  }
}

///|
fn Database::schema(self : Database) -> Array[Schema] raise ReadError {
  let rows = self.table_rows(1)
  let result : Array[Schema] = []
  for row in rows {
    if row.values.length() != 5 {
      raise Invalid("schema row must contain five fields")
    }
    let values = row.values
    let kind = schema_text(values[0])
    if kind != "table" && kind != "index" && kind != "view" && kind != "trigger" {
      raise Invalid("unknown schema object type")
    }
    let root_page = match values[3] {
      Integer(n) =>
        bounded_int(n, self.pages, "schema root page outside database")
      _ => raise Invalid("schema root page is not INTEGER")
    }
    let sql = values[4]
    match sql {
      Null | Text(_) => ()
      _ => raise Invalid("schema SQL is not TEXT or NULL")
    }
    result.push({
      kind,
      name: schema_text(values[1]),
      table_name: schema_text(values[2]),
      root_page,
      sql,
    })
  }
  result
}

///|
fn hex(bytes : Bytes) -> String {
  let result = StringBuilder(size_hint=bytes.length() * 2)
  let digits = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'a', 'b', 'c', 'd', 'e', 'f']
  for b in bytes {
    result.write_char(digits[b.to_int() >> 4])
    result.write_char(digits[b.to_int() & 15])
  }
  result.to_string()
}

///|
fn cell_json(cell : Cell) -> Json {
  match cell {
    Null => { "kind": "null" }
    Integer(n) => { "kind": "integer", "value": n.to_string() }
    Real(n) => { "kind": "real", "value": n }
    Text(text) => { "kind": "text", "value": text }
    Blob(bytes) => { "kind": "blob", "hex": hex(bytes) }
  }
}

///|
fn inspect_database(data : Bytes) -> Json raise ReadError {
  let db = open_database(data)
  let schema = db.schema()
  if db.empty_format && !schema.is_empty() {
    raise Invalid("zero schema format or encoding requires an empty schema")
  }
  let schema_json : Array[Json] = []
  let tables : Array[Json] = []
  for entry in schema {
    let sql : Json = match entry.sql {
      Text(s) => Json::string(s)
      _ => Json::null()
    }
    schema_json.push({
      "type": entry.kind,
      "name": entry.name,
      "tableName": entry.table_name,
      "rootPage": entry.root_page,
      "sql": sql,
    })
    if entry.kind == "table" {
      if entry.root_page == 0 {
        raise Unsupported("virtual tables with root page zero are unsupported")
      }
      let rows = db.table_rows(entry.root_page)
      let row_json : Array[Json] = []
      for row in rows {
        row_json.push({
          "rowid": row.rowid.to_string(),
          "values": row.values.map(cell_json),
        })
      }
      tables.push({
        "name": entry.name,
        "rootPage": entry.root_page,
        "rows": row_json,
      })
    }
  }
  {
    "ok": true,
    "pageSize": db.page_size,
    "schema": schema_json,
    "tables": tables,
  }
}

///|
fn error_json(code : String, message : String) -> String {
  let result : Json = {
    "ok": false,
    "error": { "code": code, "message": message },
  }
  result.stringify()
}

///|
pub fn inspect_bytes(data : Bytes) -> String {
  inspect_database(data).stringify() catch {
    Invalid(message) => error_json("invalid", message)
    Unsupported(message) => error_json("unsupported", message)
    Limit(message) => error_json("limit", message)
  }
}

///|
fn hex_digit(c : UInt16) -> Int32 {
  let n = c.to_int()
  if n >= 48 && n <= 57 {
    n - 48
  } else if n >= 65 && n <= 70 {
    n - 55
  } else if n >= 97 && n <= 102 {
    n - 87
  } else {
    -1
  }
}

///|
pub fn inspect_hex(text : String) -> String {
  if text.length() > 32 * 1024 * 1024 {
    return error_json("limit", "hex input exceeds 32 MiB")
  }
  if text.length() % 2 != 0 {
    return error_json("invalid", "odd hex input length")
  }
  let bytes : Array[Byte] = Array::make(text.length() / 2, 0)
  for i = 0; i < bytes.length(); i = i + 1 {
    let hi = hex_digit(text[i * 2])
    let lo = hex_digit(text[i * 2 + 1])
    if hi < 0 || lo < 0 {
      return error_json("invalid", "non-hex input")
    }
    bytes[i] = ((hi << 4) | lo).to_byte()
  }
  inspect_bytes(Bytes::from_array(bytes[:]))
}
