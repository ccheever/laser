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
loop, stripping the import of fields from number as in the other joins.

* vendor/base/004/fields.lsrk
* vendor/base/004/number.lsrk
* vendor/base/004/radix.lsrk
* vendor/plan/code/layout.lsrk

The missing names are base_read_decimal (links and native), base_padded
(display), and PLAN_CODE_LAYOUT (display). Standalone native has its own
base definitions. No edits to the shared files were made here.
