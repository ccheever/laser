# Integration handoff

Join the sources in sources.txt with all imports first. Keep one copy of
the imports from text.lsrk, shared.lsrk and digest.lsrk. Use the shared
CliBase and CliWalk declarations. The standalone build stages the Forma
edit packet, ops, requests and cli_fe_window. Omit those extra copies
when the complete producer participates.

## Checker

The adapter lends zeroed u32 storage. Keep the first 197 words plus two
per verdict. A return of 4 asks for growth and retry of the same event,
5 rejects malformed storage. Operations on the private storage require
the serialized owner. Use key and print IDs interned by content and a
job ID interned by equality of all six fields. Only the last sent job
needs a live job ID. After a transition cli_fw_pins enumerates the key
and print holds, including duplicates. The worker owns an independent
copy of the job. Release sent on disconnect, identical completion or
session close. A superseded completion can still mark a failed key.

| cli_checker_step op | Action |
|---|---|
| 0 | Made retention |
| 1 | Known after poll. Only result 2 asks for job construction |
| 2 | Resume with key, fingerprint and job. Result 6 starts and sends, 3 sends |
| 3, 4 | Complete successful or failed send |
| 5 | Disconnect |
| 6, 7, 8 | Lost, passed, failed completion |
| 9 | Query verdict, 0 absent, 1 unverified, 2 passed, 3 failed |
| 10, 11, 12 | Busy, seen failed, seen passed |

## Walk and scrub

cli_fw_file takes target equality and previous target presence plus
current existence at stage zero. At stage one pass stamp equality,
previous stamp presence and same device/inode. Stage two takes byte
digest equality. On action 5 update only the stamp. Slot cache identity
uses the params lease. The scanner and classifier return byte ranges.
Never use them after the matching design release.

For cli_fw_touched use status 0 absent, 1 parsed, 2 failed. Only slot
checks accept -4 meaning every chain. Supply token and icon names for row
checking and token names alone for slots. Keep the original snapshot
through verification and the last reply. A forced reopen drops it first.

## For the lead

No shared declaration change requested. Please supply the live params
and design generations, package operation normalization, plan results,
row and slot checker and first-refusal compile results for the final
join. The five tests include calls into resolve and direct library builds
outside the watch modules. They require the corresponding owners to
complete replay. The dependent links the library and cannot execute the
binary's private worker directly.
