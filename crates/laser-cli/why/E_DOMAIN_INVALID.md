# E_DOMAIN_INVALID

A previous trap invalidated the retained Pilot execution domain, or a request
names an older execution generation. Entry into damaged state is refused.

Send `reset` to establish a fresh generation, then recreate the program state.
A reset preserves the loaded source revision and fences old task and object
identities. Pending host operations keep their own buffers and fenced tokens
until their completions retire; reset is not proof of retirement.

Correct the original trap before rerunning the program. Inspection is copied
and cannot repair partially mutated state. Use the generation returned by
reset on subsequent requests that carry execution identities.
