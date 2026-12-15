## For the lead

The transaction cache must distinguish the entire 32-byte ConstantDerives hash and the unreachable_destructive set. Please add a companion record keyed by the existing activation input handle. The local table uses eight u32 words for the digest and an interned set handle. The output's fact_delta handle resolves to the additional page flags, CSS uses, selectors, list windows and plan facts captured by the cache.

```
pub record WebActivationKeyExtra:
	input: u32
	unreachable_destructive: u32
	constant_derives_digest: u32
```

Use one 32-byte span handle for constant_derives_digest. Use the same lifetime as WebActivationInput. Do not change the frozen fields.
