///|
test "SQLite nine-byte varints retain signed rowids" {
  let (negative, next) = varint(b"\xff\xff\xff\xff\xff\xff\xff\xff\xff", 0, 9)
  assert_true(negative == -1L)
  assert_true(next == 9)
  let (minimum, _) = varint(b"\xc0\x80\x80\x80\x80\x80\x80\x80\x00", 0, 9)
  assert_true(minimum == -9223372036854775808L)
  let truncated = try {
    ignore(varint(b"\x80", 0, 1))
    false
  } catch {
    Invalid(_) => true
    _ => false
  }
  assert_true(truncated)
}

///|
test "all signed SQLite record widths and constants" {
  let bytes : Bytes = b"\x09\x01\x02\x03\x04\x05\x06\x08\x09\x80\x80\x00\x80\x00\x00\x80\x00\x00\x00\x80\x00\x00\x00\x00\x00\x80\x00\x00\x00\x00\x00\x00\x00"
  let cells = record(bytes)
  let expected = [
    -128L, -32768L, -8388608L, -2147483648L, -140737488355328L, -9223372036854775808L,
    0L, 1L,
  ]
  assert_true(cells.length() == expected.length())
  for i = 0; i < cells.length(); i = i + 1 {
    assert_true(
      match cells[i] {
        Integer(n) => n == expected[i]
        _ => false
      },
    )
  }
  let real = record(b"\x02\x07\x3f\xf8\x00\x00\x00\x00\x00\x00")
  assert_true(
    match real[0] {
      Real(n) => n == 1.5
      _ => false
    },
  )
}

///|
test "public malformed boundaries and strict UTF-8 return errors" {
  assert_true(inspect_bytes(b"").contains("\"invalid\""))
  assert_true(inspect_hex("0").contains("\"invalid\""))
  assert_true(inspect_hex("gg").contains("\"invalid\""))
  let malformed = try {
    ignore(record(b"\x02\x0f\xff"))
    false
  } catch {
    Invalid(_) => true
    _ => false
  }
  assert_true(malformed)
  let reserved = try {
    ignore(record(b"\x02\x0a"))
    false
  } catch {
    Invalid(_) => true
    _ => false
  }
  assert_true(reserved)
}
