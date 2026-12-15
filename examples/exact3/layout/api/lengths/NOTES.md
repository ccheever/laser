## For the lead

No shared changes requested. CalcTable storage travels as a LaCalcTable
descriptor plus a synchronous Slice[u32] loan. Each expression occupies
seven words in order (px low/high, fraction low/high, coefficient low/high,
exponent). One table ID addresses one expression. The descriptor carries
the live count and comparison flag. Side bits are TRBL from bit zero.
