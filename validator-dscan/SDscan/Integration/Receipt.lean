import SInline.Integration.Receipt

-- @ref LLP 0002.003.001#713-route-b-integration-s6-and-laser-audit-cover-every-proved-image — dscan follows the existing integration boundary.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — snapshot this image's complete source inventory before receipt execution.
private def compiledHashes : String := route_receipt_hashes% "dscan"

def main (args : List String) : IO Unit :=
  SInline.Integration.writeReceipt "dscan" `SDscan compiledHashes args
