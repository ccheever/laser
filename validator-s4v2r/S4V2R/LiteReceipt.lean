import S4V2R.LiteralReceipt

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — receipt for the V2-lite recipe image only.
private def compiledHashes : String := v2r_receipt_hashes%

def main (args : List String) : IO Unit :=
  S4V2R.LiteralReceipt.write "s4lite" `S4V2R.Lite compiledHashes args
