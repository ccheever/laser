# exact-js-admit in Laser K

Experimental port of Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
Shipping Rust remains the reference. One synchronous call borrows validated
UTF-8 source and exclusive scratch and destination buffers. K allocates
token slots, cooked text, parse stacks and report space within those
loans. The caller owns their backing and releases it. No state escapes
except a completed report and optional rewritten text. A short buffer or
trap discards all unpublished work. Retry from byte zero. No persistent
session, credits or cancellation protocol.

| Rust public interface | K counterpart and owner |
|---|---|
| ModuleOrigin (AppAuthored, NodeModules) | Caller passes origin 0 or 1. |
| GrantedCapabilities { clock, timers, crypto_random }, Default | Caller passes grants bits 1, 2, 4. Zero grants nothing. |
| Disposition (AdmittedGuardedProbe, AdmittedBridgedE14, AdmittedLazyTrap, Refused) | K emits tags 0, 1, 2, 3 respectively. |
| Finding { symbol, line, byte_start, byte_end, in_function, shorthand_key, disposition, reason } | K writes a variable length record with owned UTF-8 symbol and reason, one-based line, half-open source offsets, flags and tag. |
| AdmissionReport { findings, admitted_traps, bridged_e14, guarded_probes } | K writes counts and an ordered stream. Stable selection by tag gives each list in Rust order. Caller retains the published bytes. |
| AdmissionReport::passed, ::passed_after_trap_rewrite | ja_passed and ja_passed_after_trap_rewrite on list counts. K also publishes both results in the header. |
| admit_source | ja_admit_source, K validates inputs, lexes, analyzes and publishes the report. |
| admit_and_rewrite_traps | ja_admit_and_rewrite_traps, K returns the report and appends rewritten source only on success. |

Value copies and equality use the corresponding fields. Rust debug
formatting is outside the application interface. Rust under oracle/ is
test scaffolding only.
