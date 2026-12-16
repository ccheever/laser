import Std

/- @ref LLP 0038#font-fallback-runs — detached bit-vector model
   for a full group. The prior is a label, before forcing a seam. -/
namespace Fallback

abbrev Word := BitVec 64

def octet (word prior : Word) : Word :=
  let d := word ^^^ ((word <<< 8) ||| (prior &&& 255))
  let low : Word := 0x7f7f7f7f7f7f7f7f
  let high := (d ||| ((d &&& low) + low)) &&& 0x8080808080808080
  ((high >>> 7) * 0x0102040810204080) >>> 56

def lane (word : Word) (i : Nat) := (word >>> (i * 8)) &&& 255

def change (a b bit : Word) : Word := if a = b then 0 else bit

def scalar (x prior : Word) : Word :=
  change (prior &&& 255) (lane x 0) 1 |||
  change (lane x 0) (lane x 1) 2 |||
  change (lane x 1) (lane x 2) 4 |||
  change (lane x 2) (lane x 3) 8 |||
  change (lane x 3) (lane x 4) 16 |||
  change (lane x 4) (lane x 5) 32 |||
  change (lane x 5) (lane x 6) 64 |||
  change (lane x 6) (lane x 7) 128

set_option maxHeartbeats 3000000 in
theorem agrees (x prior : Word) : octet x prior = scalar x prior := by
  simp only [octet, scalar, change, lane]
  bv_decide

#print axioms agrees
end Fallback
