## For the lead

No schema change. Use join.txt. vendor/join0.lsrk and vendor/join1.lsrk
project reachable vendor declarations excluding the existing lead providers
for base text and decimals, num records and writer. The executable path
collision in the default check was fixed in 62b976780. Do not include
the private test sources in the combined library.

At 9a723f226 the sites schema supplies SC_NONE and sc_flag. Native's
join projection now omits both identical declarations. Its standalone
build still takes them from its own schema snapshot. The Rust census
also fails unmodified here. The default check keeps the failing exit.

The join at 9a723f226 has a second issue. The links manifest now
starts with vendor/float.lsrk and the display manifest starts with
common.lsrk. Neither includes the former providers. Please insert the
following existing fragments once in oracle/combined.py before the group
loop. Strip the import of fields from number and omit its base_float
export. The latter is already supplied by links/vendor/float.lsrk.

* vendor/base/004/fields.lsrk
* vendor/base/004/number.lsrk
* vendor/base/004/radix.lsrk
* vendor/plan/code/layout.lsrk

The missing names are base_read_decimal (links and native), base_padded
(display), and PLAN_CODE_LAYOUT (display). Standalone native has its own
base definitions. No edits to the shared files were made here.

I confirmed this exact combination in scratch. With the four provider
files and the duplicate base_float omitted, the ten-group source passed
`laser check` with 0 diagnostics and 1,780 of 6,550 checks deleted on
2f0700f0. This was a source check, without the owner link or Lean proof.

The lead's read-only ledger check reports “coverage.csv differs from
the pin or group ledgers”. The parent CSV still lists the initial scan
and untouched policies. Please regenerate the crate CSV after pulling
the group's coverage.csv. I verified the two physical counts (798 and
524) and all referenced group paths against the pin.
