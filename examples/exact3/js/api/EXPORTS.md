# Stable K interface for exact-js-api

## EngineConfig v1

Apple can vendor [shared/engine_config.lsrk](shared/engine_config.lsrk) unchanged beside its bytecode carrier. This declaration-only file has no dependencies and can be imported by a native owner. For the Rust defaults and word projection, also vendor [shared/engine_defaults.lsrk](shared/engine_defaults.lsrk) beside it. Import only the names used by the caller.

```k
from "engine_config.lsrk" import EngineConfig
from "engine_defaults.lsrk" import ja_default_config

pub fn carrier_config() -> EngineConfig:
	var config=ja_default_config()
	config.runaway_timeout_ms=40
	return config
```

This mirrors the 40 ms override in `apple/tests/ibex_carrier.rs`. For the ordinary carrier use `ja_default_config()` unchanged. Pass the configuration by value with the bytecode to the live VM. Each dispatcher retains its own copy. The field names, order, widths and meanings below are fixed.

| Word | Field | Type | Rust default |
|---:|---|---|---:|
| 0 | memory_limit_bytes | u64 | 67108864 |
| 1 | runaway_timeout_ms | u64 | 2000 |
| 2 | max_stack_bytes | u64 | 1048576 |
| 3 | disable_eval | bool | true |
| 4 | freeze_intrinsics | bool | true |
| 5 | has_agent_seed | bool | false |
| 6 | agent_seed | u64 | 0 |

The two byte limits represent the host's usize. Preserve the full value when forwarding it. A false presence flag represents None. Use a zero payload for None. A true flag with payload zero represents Some(0). The optional `ja_config_word(c: EngineConfig, field: u32) -> u64` projects the seven words in order, using 0 and 1 for booleans. Other indices return zero.

The [import test](oracle/config_client.lsrk) uses just these two siblings. The [session test](oracle/config_session.lsrk) checks configuration and bytecode retention. The Apple request covers apple/src/ibex_carrier.rs, apple/src/mac_calls.rs and apple/tests/ibex_carrier.rs (1,137 lines). Adoption belongs to the Apple lane.
