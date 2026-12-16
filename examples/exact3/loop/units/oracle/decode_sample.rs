fn lo_decode_samples() -> Vec<&'static str> {
    vec![
        "",
        "check = \"x\"",
        "check = \"x\"\ngate = true\nbudget_ms = 5\nmeasured_ms = 4\n",
        "check = \"x\"\ntier = 1\n",
        "tier = 1\ncheck = \"x\"\n",
        "check = \"x\"\nplatform = \"linux\"\n",
        "check = \"x\"\nplatform = \"macos\"\n",
        "check = \"x\"\nplatform = \"windows\"\n",
        "check = \"x\"\nplatform = 1\n",
        "gate = true\n",
        "check = 1\n",
        "check = \"x\"\nbudget_ms = -1\n",
        "check = \"x\"\nbudget_ms = \"5\"\n",
        "check = \"x\"\nbudget_ms = 1.5\n",
        "check = \"x\"\nmeasured_ms = 9223372036854775807\n",
        "check = \"x\"\nreadings_ms = [1, 2, 3, 4, 5]\n",
        "check = \"x\"\nreadings_ms = [1, 2, 3, 4]\n",
        "check = \"x\"\nreadings_ms = [1, 2, 3, 4, 5, 6]\n",
        "check = \"x\"\nreadings_ms = [1, 2, 3, 4, -5]\n",
        "check = \"x\"\nreadings_ms = 5\n",
        "check = \"x\"\nhourly_seconds = 2.5\n",
        "check = \"x\"\nhourly_seconds = 3\n",
        "check = \"x\"\nhourly_seconds = nan\n",
        "check = \"x\"\nhourly_seconds = -inf\n",
        "check = \"x\"\nhourly_seconds = -0.0\n",
        "check = \"x\"\nhourly_seconds = 1e308\n",
        "check = \"x\"\nmax_format_files = 0\n",
        "check = \"x\"\nmax_format_files = -2\n",
        "check = \"x\"\nsimulator_slots = 3\n",
        "check = \"x\"\nunavailable_exit = 77\n",
        "check = \"x\"\nunavailable_exit = -1\n",
        "check = \"x\"\nunavailable_exit = 2147483648\n",
        "check = \"x\"\nunavailable_exit = -2147483648\n",
        "check = \"x\"\nexclusive = [\"a\", \"b\"]\nprebuilt = [\"cache:x\"]\npublishes = \"cache:y\"\n",
        "check = \"x\"\nexclusive = \"a\"\n",
        "check = \"x\"\nexclusive = [1]\n",
        "check = \"x\"\npaths = [\"a\", \"b/\", \".\", \"\"]\n",
        "check = \"x\"\nrequires = []\n",
        "check = \"x\"\nrequires = [\"which x\"]\nunavailable_exit = 3\n",
        "check = \"x\"\nwhole_tables = true\ncargo_inputs = true\nquiet = true\ndaily = true\nwarm = true\nblock_on_dependency_change = true\n",
        "check = \"x\"\nquiet = false\n",
        "check = \"x\"\nquiet = \"yes\"\n",
        "check = \"x\"\nreason = \"why\"\n",
        "check = \"x\"\nreason = [1, {a = 2}]\n",
        "check = \"x\"\n[reason]\nnested = true\n",
        "check = \"x\"\n[awaited]\nreason = \"r\"\nuntil = \"u\"\n",
        "check = \"x\"\n[awaited]\nreason = \"r\"\nuntil = \"u\"\ndiagnostic = \"line\"\n",
        "check = \"x\"\n[awaited]\nreason = \"r\"\n",
        "check = \"x\"\n[awaited]\nreason = \"r\"\nuntil = \"u\"\nextra = 1\n",
        "check = \"x\"\nawaited = \"soon\"\n",
        "check = \"x\"\nawaited = { reason = \"r\", until = \"u\" }\n",
        "check = \"x\"\ngate = false\npackage = \"p\"\nbuilds = \"b\"\ntool_build = \"cargo build -p p\"\n",
        "check = \"x\"\nprepare = \"a\"\nbuild_prepare = \"b\"\n",
        "check = \"x\"\ncheck = \"y\"\n",
        "check = \"x\"\n[paths]\n",
        "check = \"x\"\npaths = [\n  \"a\",\n  \"b\",\n]\n",
        "check = 'literal \\n'\n",
        "check = \"\"\"\nmulti\nline\"\"\"\n",
        "check = \"esc\\u00e9\\t\"\n",
        "check = \"x\"\n# comment\ngate = true # trailing\n",
        "check = \"x\"\ngate = tru\n",
        "check = \"x\"\n=\n",
        "check = \"x\ngate = true\n",
        "check = \"x\"\n\"quoted key\" = 1\n",
        "check = \"x\"\nexclusive.a = 1\n",
        "\u{feff}check = \"x\"\n",
        "check = \"é\"\nunknown_é = 1\n",
        "check = \"x\"\nbudget_ms = 0x10\nlinux_budget_ms = 1_000\n",
        "check = \"x\"\nbudget_ms = 18446744073709551615\n",
        "check = \"x\"\n[[awaited]]\nreason = \"r\"\nuntil = \"u\"\n",
        "check = \"x\"\ngate = 2024-01-01\n",
        "check = \"x\"\nawaited = []\n",
        "check = \"x\"\nawaited = [\"r\"]\n",
        "check = \"x\"\nawaited = [\"r\", \"u\"]\n",
        "check = \"x\"\nawaited = [\"r\", \"u\", \"d\"]\n",
        "check = \"x\"\nawaited = [\"r\", \"u\", \"d\", \"e\"]\n",
        "check = \"x\"\nawaited = [1]\n",
        "check = \"x\"\nawaited = [\"r\", 2]\n",
        "check = \"x\"\n[[awaited]]\n[[awaited]]\n",
        "check = \"x\"\nawaited = [{reason = \"r\", until = \"u\"}]\n",
        "check = \"x\"\nreadings_ms = []\n",
        "check = \"x\"\nreadings_ms = [[1], 2, 3, 4, 5]\n",
        "check = \"x\"\nexclusive = [[\"a\"]]\n",
        "check = \"x\"\nawaited = [1.5]\n",
        "check = \"x\"\nawaited = [3e0]\n",
        "check = \"x\"\nawaited = [1e300]\n",
        "check = \"x\"\nawaited = [-7]\n",
        "check = \"x\"\nawaited = [true]\n",
        "check = \"x\"\nawaited = [\"r\", 1979-05-27]\n",
        "check = \"x\"\nawaited = [\"r\", \"u\", [\"d\"]]\n",
        "check = \"x\"\nawaited = [\"r\", \"u\", {a = 1}]\n",
        "check = \"x\"\nawaited = [\"r\", \"u\", 3]\n",
        "check = \"x\"\nawaited = [\"r\", \"u\", \"d\"]\nwarm = \"no\"\n",
        "warm = \"no\"\ncheck = \"x\"\nawaited = [\"r\", \"u\", \"d\"]\n",
        "budget_ms = \"a\"\ncheck = \"x\"\nawaited = []\n",
        "check = \"x\"\nawaited = []\nbudget_ms = \"a\"\n",
        "check = \"x\"\nawaited = [\"r\", \"u\", \"d\"]\nzzz = 1\n",
        "awaited = [\"r\", \"u\", \"d\"]\n",
        "check = \"x\"\ngate = true\nawaited = [\"r\", \"u\", \"line\"]\nexclusive = [\"a\"]\n",        // A variant written as a table is named by its key.
        "check = \"x\"\nplatform.package = \"p\"\n",
        "check = \"x\"\nplatform = { package = \"p\" }\n",
        "check = \"x\"\nplatform = {package=\"p\"}\n",
        "check = \"x\"\n[platform]\npackage = \"p\"\n",
        "check = \"x\"\nplatform.\"pack age\" = \"p\"\n",
        "check = \"x\"\nplatform.'q' = 1\n",
        "check = \"x\"\nplatform . zz\t=\t[1]\n",
        "check = \"x\"\nplatform.linux = \"p\"\n",
        "check = \"x\"\nplatform.linux = 1\n",
        "check = \"x\"\nplatform.linux = {}\n",
        "check = \"x\"\nplatform.linux = { a = 1 }\n",
        "check = \"x\"\nplatform.linux = []\n",
        "check = \"x\"\nplatform.macos = true\n",
        "check = \"x\"\n[platform.linux]\n",
        "check = \"x\"\nplatform = { macos = {} }\n",
        "check = \"x\"\nplatform = { macos = 1.5 }\n",
        "check = \"x\"\n[platform]\nlinux = 1979-05-27\n",
        "check = \"x\"\nplatform.linux = [1]\n",
        "check = \"x\"\nplatform.linux = [[]]\n",
        "check = \"x\"\nplatform.linux = { a = {} }\n",
        "check = \"x\"\nplatform.linux = 1\nbudget_ms = \"a\"\n",
        "budget_ms = \"a\"\nplatform.linux = 1\ncheck = \"x\"\n",
        "zzz = 1\nplatform.linux = 1\ncheck = \"x\"\n",
        "platform.linux = 1\n",
        "check = \"x\"\nplatform.linux = 1\nzzz = 1\n",
        "check = \"x\"\n[platform.foo]\n",
        "check = \"x\"\n[ platform . \"q r\" ]\n",
        "check = \"x\"\n[[platform.foo]]\n",
        "check = \"x\"\nplatform = { package =\n \"p\" }\n",
        "check = \"x\"\nplatform = { package = \r\n\"p\" }\n",
        "check = \"x\"\nplatform = { pack\n = \"p\" }\n",
        "check = \"x\"\n[ platform . \"[q] r\" ]\n",
        "check = \"x\"\n[platform.\"a\\\"b\"]\n",
        "check = \"x\"\nplatform.zz = [1]\n",
        "check = \"x\"\nplatform = { p#ack\n = \"p\" }\n",
        "check = \"x\"\nplatform = {}\n",
        "check = \"x\"\nplatform = { a = 1, b = 2 }\n",
        // Every field present, so no defaulted row ends the projection.
        r#"whole_tables = true
cargo_inputs = true
quiet = true
daily = true
warm = true
block_on_dependency_change = true
check = "c"
prepare = "p"
build_prepare = "bp"
tool_build = "cargo build -p t"
hourly_seconds = 1.5
budget_ms = 10
linux_budget_ms = 11
measured_ms = 12
readings_ms = [1, 2, 3, 4, 5]
max_format_files = 3
platform = "macos"
publishes = "pub"
simulator_slots = 2
builds = "b"
gate = false
unavailable_exit = -3
package = "pkg"
exclusive = ["x", "y"]
prebuilt = ["q"]
paths = ["a", "b/c"]
requires = ["which r", "which s"]
[awaited]
reason = "r"
until = "u"
diagnostic = "d"
"#,
        r#"requires = ["z"]
paths = ["p"]
prebuilt = ["o"]
exclusive = ["e"]
package = "k"
awaited = ["r", "u", "d"]
unavailable_exit = 9
gate = true
builds = "b"
simulator_slots = 0
publishes = "x"
platform = "linux"
max_format_files = 0
readings_ms = [0, 0, 0, 0, 0]
measured_ms = 0
linux_budget_ms = 0
budget_ms = 0
hourly_seconds = 0.0
tool_build = "t"
build_prepare = "b"
prepare = "p"
check = "c"
block_on_dependency_change = false
warm = false
daily = false
quiet = false
cargo_inputs = false
whole_tables = false
"#,
        // Shapes the decode sweep showed no vector reaching: a false or
        // non-finite sequence element, a float shown without a point that
        // ends in 9, a comment after the sequence, a variant key at the
        // root, two variant entries, an array of variant tables, a table
        // awaited beside another refusal, and an accepted sequence beside
        // long strings and large numbers.
        "check = \"x\"\nawaited = [false]\n",
        "check = \"x\"\nawaited = [\"r\", 9.0]\n",
        "check = \"x\"\nawaited = [\"r\", \"u\", 19e0]\n",
        "check = \"x\"\nawaited = [inf]\n",
        "check = \"x\"\nawaited = [\"r\", -inf]\n",
        "check = \"x\"\nawaited = [\"r\", \"u\", nan]\n",
        "check = \"x\"\nawaited = [\"r\", \"u\", 1.0000000000000002]\n",
        "check = \"x\"\nawaited = [] # later\n",
        "check = \"x\"\nawaited = [\"r\"]   # later\n",
        "linux = 1\n",
        "macos = \"m\"\n",
        "check = \"x\"\nplatform = { linux = 1, macos = 2 }\n",
        "check = \"x\"\nplatform = { linux = [1], zz = {} }\n",
        "check = \"x\"\n[[platform.linux]]\n",
        "check = \"x\"\n[[platform.macos]]\na = 1\n",
        "check = 1\n[awaited]\nreason = \"r\"\nuntil = \"u\"\n",
        "check = 1\nawaited = { reason = \"r\" }\n",
        "budget_ms = 100000\ncheck = \"x\"\nawaited = [\"r\", \"u\", \"d\"]\npackage = \"p\"\nmeasured_ms = 4000000000\n",
        "awaited = [\"reason\", \"until\", \"diagnostic\"]\ncheck = \"cargo test -p exact-loop --lib\"\nunavailable_exit = -1\nprebuilt = [\"a\", \"b\"]\nwhole_tables = true\n",
        "check = \"cargo test -p exact-loop --lib -- units\"\nawaited = [\"r\", \"u\", \"d\"]\nhourly_seconds = 3600.5\nlinux_budget_ms = 70000\n",
        // A key that sorts before awaited is refused first, even when the
        // awaited sequence is itself refused or accepted (retest of line
        // 295, 2026-12-16).
        "a = 1\nawaited = [1]\n",
        "\"Z\" = 0\nawaited = [true]\ncheck = \"x\"\n",
        "aa = 1\nawaited = [\"r\", \"u\"]\ncheck = \"x\"\n",
        "a = 1\nawaited = [\"r\", \"u\", \"d\"]\n",
    ]
}

// Numbers that do not fit a 64-bit word, beside other refusals. Rust's
// toml converts a scalar only when its field is deserialized. The
// vendored reader converts while reading, so several of these differ.
fn lo_decode_numbers() -> Vec<&'static str> {
    vec![
        "check = \"x\"\nbudget_ms = 18446744073709551615\n",
        "check = \"x\"\nbudget_ms = 18446744073709551616\n",
        "check = \"x\"\nbudget_ms = 9223372036854775807\n",
        "check = \"x\"\nbudget_ms = 9223372036854775808\n",
        "check = \"x\"\nunavailable_exit = 9223372036854775808\n",
        "check = \"x\"\nunavailable_exit = -9223372036854775809\n",
        "check = \"x\"\nhourly_seconds = 1e400\n",
        "check = \"x\"\nhourly_seconds = 18446744073709551616\n",
        "check = \"x\"\nzzz = 1e400\n",
        "zzz = 18446744073709551616\ncheck = \"x\"\n",
        "check = \"x\"\nreadings_ms = [1, 2, 3, 4, 1e400]\n",
        "check = \"x\"\nreadings_ms = [1, 2, 3, 4, 18446744073709551615]\n",
        "budget_ms = 18446744073709551616\n",
        "budget_ms = 1e400\n",
        "check = \"x\"\nmax_format_files = 18446744073709551615\n",
        "check = \"x\"\nsimulator_slots = 4294967296\n",
        "check = \"x\"\nbudget_ms = 0x10000000000000000\n",
        "check = \"x\"\nbudget_ms = 1_8446_744_073_709_551_616\n",
        "check = \"x\"\naa = 18446744073709551616\nbudget_ms = 1e400\n",
        "check = \"x\"\nbudget_ms = 1e400\nzz = 18446744073709551616\n",
        "check = \"x\"\nexclusive = [18446744073709551616]\n",
        "check = \"x\"\ngate = 18446744073709551616\n",
        "check = \"x\"\n[awaited]\nreason = 1e400\nuntil = \"u\"\n",
        "check = \"x\"\nawaited = [\"r\", \"u\", 18446744073709551616]\n",
        "check = \"x\"\nawaited = [\"r\", 1e400]\n",
        "check = \"x\"\nt = {a = 18446744073709551616}\n",
        "check = \"x\"\nbudget_ms = -0\nlinux_budget_ms = +7\n",
        "check = \"x\"\nhourly_seconds = 1e-400\n",
    ]
}
