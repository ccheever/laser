"""The same N small functions in S, Rust, C and Zig, into a folder: gen.py N FOLDER. Each has two loops, an array, a record and checks, and one door calls all of them."""
import sys
n = int(sys.argv[1]); out = sys.argv[2]
S = ["record Row:\n\tid, price, qty: u32\n\tactive: bool\n"]
R = ["#[repr(C)] #[derive(Clone, Copy)] pub struct Row { pub id: u32, pub price: u32, pub qty: u32, pub active: bool }\n"]
C = ["#include <stdint.h>\n#include <stdbool.h>\ntypedef struct { uint32_t id, price, qty; bool active; } Row;\n"]
Z = ["const Row = extern struct { id: u32, price: u32, qty: u32, active: bool };\n"]
for i in range(n):
    k, m, sh = i * 7919 % 1009 + 1, i % 13 + 3, i % 7 + 1
    S.append(f"""fn f{i}(rows: Row[], edit seen: u32[], start: u32) -> u64:
	var sum: u64 = start
	for r, j in rows:
		if r.active and r.price % {m} != 0: sum += u64(r.price) * r.qty + {k}
		else if j < seen.len: seen[j] = seen[j] +% (r.id >> {sh})
	var at: u32 = 0
	while at < seen.len and seen[at] != start:
		sum = sum ^ (u64(seen[at]) << {sh})
		at += 1
	return sum % 1000003
""")
    R.append(f"""#[inline(never)] fn f{i}(rows: &[Row], seen: &mut [u32], start: u32) -> u64 {{
    let mut sum: u64 = start as u64;
    for (j, r) in rows.iter().enumerate() {{
        if r.active && r.price % {m} != 0 {{ sum += r.price as u64 * r.qty as u64 + {k}; }}
        else if j < seen.len() {{ seen[j] = seen[j].wrapping_add(r.id >> {sh}); }}
    }}
    let mut at = 0;
    while at < seen.len() && seen[at] != start {{
        sum ^= (seen[at] as u64) << {sh};
        at += 1;
    }}
    sum % 1000003
}}
""")
    C.append(f"""static __attribute__((noinline)) uint64_t f{i}(const Row *rows, uint32_t n, uint32_t *seen, uint32_t m, uint32_t start) {{
    uint64_t sum = start;
    for (uint32_t j = 0; j < n; j++) {{
        if (rows[j].active && rows[j].price % {m} != 0) sum += (uint64_t)rows[j].price * rows[j].qty + {k};
        else if (j < m) seen[j] += rows[j].id >> {sh};
    }}
    uint32_t at = 0;
    while (at < m && seen[at] != start) {{ sum ^= (uint64_t)seen[at] << {sh}; at++; }}
    return sum % 1000003;
}}
""")
    Z.append(f"""noinline fn g{i}(rows: []const Row, seen: []u32, start: u32) u64 {{
    var sum: u64 = start;
    for (rows, 0..) |r, j| {{
        if (r.active and r.price % {m} != 0) {{ sum += @as(u64, r.price) * r.qty + {k}; }}
        else if (j < seen.len) {{ seen[j] = seen[j] +% (r.id >> {sh}); }}
    }}
    var at: usize = 0;
    while (at < seen.len and seen[at] != start) : (at += 1) {{ sum ^= @as(u64, seen[at]) << {sh}; }}
    return sum % 1000003;
}}
""")
S.append("pub fn all(rows: Row[], edit seen: u32[]) -> u64:\n\tvar sum: u64 = 0\n" + "".join(f"\tsum += f{i}(rows, edit seen, {i})\n" for i in range(n)) + "\treturn sum\n")
R.append("#[unsafe(no_mangle)] pub extern \"C\" fn all(p: *const Row, n: u32, q: *mut u32, m: u32) -> u64 {\n    let (rows, seen) = unsafe { (std::slice::from_raw_parts(p, n as usize), std::slice::from_raw_parts_mut(q, m as usize)) };\n    let mut sum = 0u64;\n" + "".join(f"    sum += f{i}(rows, seen, {i});\n" for i in range(n)) + "    sum\n}\n")
C.append("uint64_t all(const Row *p, uint32_t n, uint32_t *q, uint32_t m) {\n    uint64_t sum = 0;\n" + "".join(f"    sum += f{i}(p, n, q, m, {i});\n" for i in range(n)) + "    return sum;\n}\n")
Z.append("export fn all(p: [*]const Row, n: u32, q: [*]u32, m: u32) u64 {\n    var sum: u64 = 0;\n" + "".join(f"    sum += g{i}(p[0..n], q[0..m], {i});\n" for i in range(n)) + "    return sum;\n}\n")
for e, t in ("lsrr", S), ("rs", R), ("c", C), ("zig", Z):
    open(f"{out}/big.{e}", "w").write("".join(t))
