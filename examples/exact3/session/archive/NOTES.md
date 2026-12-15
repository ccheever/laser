## For the lead

Use the parent types.lsrk once. Archive needs no new shared declaration.
SesCapability.kind is 0 for OneShot, 1 for Subscription, 2 for Durable
Idempotent and 3 for Durable Unknown, as in the model port. The byte
in the holder key is this ordinal plus one. Neither ticket nor generation
uses a sentinel. Carry the presence of the optional generation separately.
