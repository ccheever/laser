# Migration study

The stock release library answered 132 calls from 29 tests. Capturing
the calls at the imported function retained computed inputs and repeat
migrations. The first slice only replayed the two diagnostic predicates,
with exact, truncated and extended IDs. The initial 39 three-arm checks
refused a changed legacy ID. This gives no evidence about replacement
order, ownership or performance yet.
