# For the lead

The flat build reads the unchanged schema ROM and its row helpers.
The input is the validated colors group. Each role has four UTF-8
names and two pairs of hex strings. K reads those strings in place.

* ks_role accepts UTF-8 and returns 256 for no role. ks_role_flags
  consumes name, iOS and macOS. The low five bits denote CSS system,
  web accent, iOS accent, macOS accent and any tint prefix.
* ks_role_pair packs light in the low word and dark in the high
  word. An absent row has zero bits and maps to Fixed transparent.
  ks_theme_property writes UTF-8 and returns the required size.
* ks_native_name_ok is case sensitive. ks_platform_literal takes
  the original bytes and a cursor initially zero. Resume at the high
  32 bits of the previous answer, the exclusive end. Low bits give
  the start. Zero stops the scan.
* ks_parse_platform gives three optional (offset,length) ranges in
  iOS, macOS, web order, followed by a pair flag and two RGBA words.
  Source ranges refer to the untrimmed input. The output text is
  canonical CSS for the wire. Minus one refuses. Below minus one
  retry with -2 minus the result bytes. ks_platform_slot takes the
  count and first equal index or count. An index equal to the count
  requests publication. UINT32_MAX requests the concrete fallback.
* ks_roles_table consumes (target << 8) | role. A non-role payload
  has target 256. Creation uses the full input as initial entries.
  An edit appends changes to the published entries. Supply one
  output index per input. Read only the returned prefix. UINT32_MAX
  reports malformed buffer lengths. ks_roles_override takes the
  resulting table, returning an index or its length on a miss.
  ks_roles_generation combines report and session counters modulo
  2^64. Keep all selected wide payloads before releasing prior ones.
* ks_reports consumes the old table in key order and incoming reports
  in arrival order. Each u64 packs a reference (role id, or platform
  id plus 256) above bit 32, dark in bit 32 and RGBA below it. Use
  UINT64_MAX for rejected references including absent platforms.
  Return low word gives required output words in key order, bit 32
  requests publication and a generation advance under the write lock.
  The full key space is two appearances times (256 + 1024).
