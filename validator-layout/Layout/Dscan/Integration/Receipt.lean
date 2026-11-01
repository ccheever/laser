import SInline.Integration.Receipt

-- @ref LLP 0002.003.001#718-the-laid-out-dscan-image-proved — bind the measured v2 image without changing its proof.
private def compiledHashes : String := route_receipt_hashes% "layout"

def main (args : List String) : IO Unit :=
  SInline.Integration.writeReceipt "layout" `Layout.Dscan compiledHashes args
