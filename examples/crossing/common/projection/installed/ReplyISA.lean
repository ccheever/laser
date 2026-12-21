-- @ref LLP 0049.017.014#chunk-contracts
import GateISA
namespace ReaderISA
open O2.ISA Arm64
set_option maxHeartbeats 1600000

def address (s : K) := s.x 0 + (narrow (s.x 4) <<< 2)
def read (s : K) := widen (s.mem.read32 (address s))
def miss : U := 4294967296
def value (s : K) := if pass s then read s else miss

-- This interface has no cut addresses, instruction count, or flags.
-- A rejected request requires no read permission on the payload.
def Allowed (s : K) := s.mem.canWrite (s.x 5) 8 ∧ (pass s → s.mem.canRead (address s) 4)
def Kept (scratch : Bool) (s t : K) := ∀ r, r ≠ 0 → r ≠ 8 →
  (r ≠ 9 ∨ scratch = false) → t.x r = s.x r
structure EndState (scratch : Bool) (s t : K) : Prop where
  regs : Kept scratch s t
  stack : t.sp = s.sp
  status : t.x 0 = 0
  image : t.mem = s.mem.write64 (s.x 5) (value s)
def Executes (w : List I) (scratch : Bool) :=
  ∀ s, Allowed s → ∃ t, Leg w 0 s none t ∧ EndState scratch s t

def written (s : K) := {s with mem := s.mem.write64 (s.x 5) (s.x 8)}
def exitState (s : K) := (written s).set 0 0

structure Reply (w : List I) (i : Nat) : Prop where
  store : CorrectAt w i (.str .X64 (.gpr 8) (.Offset (.gpr 5) 0))
  clear : CorrectAt w (i+1) (.moveWide .W32 .MOVZ (.gpr 0) 0 0)
  ret : CorrectAt w (i+2) (.ret (.gpr 30))

variable {w : List I} {i : Nat}

-- The result store must preserve executable memory before the next fetch.
theorem reply (tail : Reply w i) (s : K) (wr : s.mem.canWrite (s.x 5) 8) :
    Leg w i s none (exitState s) := by
  have write : Leg w i s (some (i+1)) (written s) := by
    apply along tail.store
    intro q pc
    change (if !s.mem.canWrite (s.x 5+0) 8 then _
      else K.place {s with mem := s.mem.write64 (s.x 5+0) (s.x 8)} q (pc+4)) = _
    rw [show s.x 5+0 = s.x 5 from BitVec.add_zero _,wr]
    rfl
  have clear : Leg w (i+1) (written s) (some (i+2)) (exitState s) :=
    along tail.clear (fun _ _ => rfl)
  have ret : Leg w (i+2) (exitState s) none (exitState s) :=
    returning tail.ret (fun _ _ => rfl)
  exact write.thenAt (clear.next ret) (stable64 _ _ _ wr).loaded

abbrev Fallback (w : List I) (i : Nat) :=
  CorrectAt w i (.moveWide .W64 .MOVZ (.gpr 8) 1 32)

theorem fallback (f : Fallback w i) (s : K) :
    Leg w i s (some (i+1)) (s.set 8 miss) :=
  along f (fun _ _ => rfl)

abbrev Indexed (w : List I) (i : Nat) :=
  CorrectAt w i (.ldr .W32 .W32 false (.gpr 8) (.RegOffset (.gpr 0) (.gpr 4) .UXTW 2))

theorem indexed (f : Indexed w i) (s : K) (rd : s.mem.canRead (address s) 4) :
    Leg w i s (some (i+1)) (s.set 8 (read s)) := by
  apply along f
  intro q pc
  change (if !s.mem.canRead (address s) 4 then _
    else (s.set 8 (narrow (read s))).place q (pc+4)) = _
  rw [rd]
  simp only [read,narrow,lowWiden]
  rfl

structure Split (w : List I) (i : Nat) : Prop where
  add : CorrectAt w i (.addSubExt .W64 .ADD (.gpr 9) (.gpr 0) (.gpr 4) .UXTW 2)
  load : CorrectAt w (i+1) (.ldr .W32 .W32 false (.gpr 8) (.Offset (.gpr 9) 0))

theorem splitLoad (f : Split w i) (s : K) (rd : s.mem.canRead (address s) 4) :
    Leg w i s (some (i+2)) ((s.set 9 (address s)).set 8 (read s)) := by
  have plus : Leg w i s (some (i+1)) (s.set 9 (address s)) := by
    apply along f.add
    refine result (AddWithCarry64 (s.x 0) (narrow (s.x 4) <<< 2) false).1
      (fun _ _ => rfl) (add64 _ _)
  apply plus.next
  apply along f.load
  intro q pc
  change (if !s.mem.canRead (address s+0) 4 then _
    else ((s.set 9 (address s)).set 8 (narrow (widen (s.mem.read32 (address s+0))))).place q (pc+4)) = _
  rw [show address s+0 = address s from BitVec.add_zero _,rd]
  simp only [narrow,lowWiden]
  rfl

end ReaderISA
