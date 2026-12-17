-- Only K changes, from a^word to word-%a. Arguments are in caller
-- order. The machine still computes XOR.
theorem wrongHelper : ¬ Direct.AllInputs :=
  Refute.separates Direct.trial 1 1 (by decide)
    (1,[(8,18446744073709551613),(0,5)]) (1,[(8,3),(0,11)]) (by decide +kernel) (by decide)
