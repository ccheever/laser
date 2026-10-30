import SInline.Integration.Receipt

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — snapshot this image's complete source inventory before receipt execution.
private def compiledHashes : String := route_receipt_hashes% "promote"

def main (args : List String) : IO Unit :=
  SInline.Integration.writeReceipt "promote" `SPromote compiledHashes args
