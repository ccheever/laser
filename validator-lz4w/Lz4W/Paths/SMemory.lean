import Lz4W.Machine

/-! [observed] Byte-prefix helpers for the shortcut's sequential transfers.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — preserve the memory snapshot at each load.
-/
namespace Lz4W.Paths.S
open Validator Arm64 Machine Split
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

/-- [observed] The periodic target supplies each sequential transfer's lanes. -/
theorem match_transfer (m : Mem) (dst : Addr) (history : ByteArray)
    (off len copied count : Nat) (ho : 0 < off) (hh : off ≤ history.size)
    (hc : count ≤ off) (hl : copied + count ≤ len)
    (hb : history.size + len < 2^64)
    (hp : Prefix m dst (history ++ Lz4Spec.matchBytes history off len)
      (history.size + copied)) :
    Prefix (m.writeLE (ptr dst (history.size + copied)) count
      (m.readLE (ptr dst (history.size + copied - off)) count)) dst
      (history ++ Lz4Spec.matchBytes history off len) (history.size + copied + count) := by
  apply transfer_prefix
  · simp only [ByteArray.size_append, Lz4Spec.matchBytes_size]; omega
  · omega
  · omega
  · omega
  · exact hp
  · intro j hj
    have he := Lz4Spec.match_recurrence history off len (copied+j) ho hh (by omega)
    dsimp at he
    simpa only [show history.size + (copied+j) = history.size + copied + j by omega,
      show history.size + copied + j - off = history.size + copied - off + j by omega] using he

end Lz4W.Paths.S
