import SInline.Integration.Receipt

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — bind the inline receipt to its current sources.
private def compiledHashes : String := route_receipt_hashes% "inline"

def main (args : List String) : IO Unit :=
  SInline.Integration.writeReceipt "inline" `SInline compiledHashes args
