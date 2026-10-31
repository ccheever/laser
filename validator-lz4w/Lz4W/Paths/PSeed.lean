import Lz4W.Paths.PPeriodic

/-! [inferred] The small seed is sequential: offset three's fourth byte
already reads the first seed store. Its word load is taken only after all
four byte stores, and its phase is measured from this match's start.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — phase-preserving 3/5/6/7 seed.
-/
namespace Lz4W.Paths.P
open Validator Arm64 Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

def transfer (m : Mem) (dst : Addr) (source target width : Nat) : Mem :=
  m.writeLE (ptr dst target) width (m.readLE (ptr dst source) width)

def seedFirstFour (m : Mem) (dst : Addr) (start off : Nat) : Mem :=
  let m := transfer m dst (start - off) start 1
  let m := transfer m dst (start - off + 1) (start + 1) 1
  let m := transfer m dst (start - off + 2) (start + 2) 1
  transfer m dst (start - off + 3) (start + 3) 1

def seedLoadAdjust (off : Nat) : Nat := if off = 3 then 1 else 4

def seedReadAdjust (off : Nat) : Nat := if off = 3 then 2 else 8 - off

def seedMemory (m : Mem) (dst : Addr) (start off : Nat) : Mem :=
  transfer (seedFirstFour m dst start off) dst
    (start - off + seedLoadAdjust off) (start + 4) 4

theorem seed_first_four (dst : Addr) (history : ByteArray) (off : Nat) (m : Mem)
    (ho : 0 < off) (hh : off ≤ history.size)
    (hn : NoWrap dst (history.size + 8)) (h : Prefix dst history off 0 m) :
    Prefix dst history off 4 (seedFirstFour m dst history.size off) := by
  have nw (j : Nat) (hj : j ≤ 8) : NoWrap dst (history.size + j) := by
    unfold NoWrap at *
    omega
  have h1 := prefix_transfer_original dst history off 0 1 m ho hh (by omega)
    (nw 1 (by omega)) h
  simp only [Nat.add_zero, Nat.zero_add] at h1
  have h2 := prefix_transfer_original dst history off 1 1 _ ho hh (by omega)
    (nw 2 (by omega)) h1
  have eq1 : history.size + 1 - off = history.size - off + 1 := by omega
  simp only [eq1] at h2
  have h3 := prefix_transfer_original dst history off 2 1 _ ho hh (by omega)
    (nw 3 (by omega)) h2
  have eq2 : history.size + 2 - off = history.size - off + 2 := by omega
  simp only [eq2] at h3
  have h4 := prefix_transfer_original dst history off 3 1 _ ho hh (by omega)
    (nw 4 (by omega)) h3
  have eq3 : history.size + 3 - off = history.size - off + 3 := by omega
  simpa only [seedFirstFour, transfer, eq3] using h4

theorem seed_load_distance (off : Nat) (ho : off = 3 ∨ off = 5 ∨ off = 6 ∨ off = 7) :
    4 ≤ off + 4 - seedLoadAdjust off ∧
      (off + 4 - seedLoadAdjust off) % off = 0 ∧
      seedLoadAdjust off ≤ off := by
  rcases ho with rfl | rfl | rfl | rfl <;> decide

theorem seed_prefix (dst : Addr) (history : ByteArray) (off : Nat) (m : Mem)
    (ho : off = 3 ∨ off = 5 ∨ off = 6 ∨ off = 7) (hh : off ≤ history.size)
    (hn : NoWrap dst (history.size + 8)) (h : Prefix dst history off 0 m) :
    Prefix dst history off 8 (seedMemory m dst history.size off) := by
  have positive : 0 < off := by rcases ho with rfl | rfl | rfl | rfl <;> decide
  have first := seed_first_four dst history off m positive hh hn h
  obtain ⟨wide, period, adjust⟩ := seed_load_distance off ho
  have eq : history.size + 4 - (off + 4 - seedLoadAdjust off) =
      history.size - off + seedLoadAdjust off := by omega
  simpa only [eq, seedMemory, transfer] using
    prefix_transfer dst history off 4 (off + 4 - seedLoadAdjust off) 4
      _ positive hh period (by omega) wide hn first

theorem seed_read_phase (start off : Nat)
    (ho : off = 3 ∨ off = 5 ∨ off = 6 ∨ off = 7) (hh : off ≤ start) :
    start - off + seedReadAdjust off = start + 8 - Split.seedDistance off ∧
      Split.seedDistance off ≤ off + 8 := by
  rcases ho with rfl | rfl | rfl | rfl <;>
    simp [seedReadAdjust, Split.seedDistance] <;> omega

theorem seed_next_eight (dst : Addr) (history : ByteArray) (off : Nat) (m : Mem)
    (ho : off = 3 ∨ off = 5 ∨ off = 6 ∨ off = 7) (hh : off ≤ history.size)
    (hn : NoWrap dst (history.size + 16)) (h : Prefix dst history off 0 m) :
    Prefix dst history off 16
      (transfer (seedMemory m dst history.size off) dst
        (history.size - off + seedReadAdjust off) (history.size + 8) 8) := by
  obtain ⟨phase, back⟩ := seed_read_phase history.size off ho hh
  have hn8 : NoWrap dst (history.size + 8) := by unfold NoWrap at *; omega
  have seeded := seed_prefix dst history off m ho hh hn8 h
  simpa only [phase, transfer] using
    prefix_transfer_eight dst history off 8 (Split.seedDistance off) _
      (Split.seed_distance_valid off ho) hh back hn seeded

end Lz4W.Paths.P
