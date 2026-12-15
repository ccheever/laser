# Frame executor

| Rust | K | Loan |
|---|---|---|
| forecast_period_ns and update_period_ns | gm_executor_period | K selects measured or fallback cadence and publishes the next display history. |
| secs_to_ns | gm_executor_seconds | K reuses the exact duration conversion from reports and distinguishes positive subnanosecond targets from missing values. |
| wait | gm_executor_wait | K selects wake, deadline, park, rest, display, resume and forecast. The retained forecast stays fixed on early wake. |
| expires and rate | gm_executor_expiry and gm_executor_rate | K saturates presentation expiry and computes the ceiling period. |

Run ./check.sh for Rust comparisons and the parent check for real
display-link wake, device-loss and recovery tests. Rust still owns notice
and binding lifetimes, locking and thread parking, display-link teardown,
manifest registration and device reconstruction.

Scaffolding includes 301 Rust oracle lines and 69 Rust adapter lines.
The [parent inventory](../README.md#scaffolding) also counts overlay edits.
