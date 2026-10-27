import S6.Helpers.Trimmed
import Validator.Showcase.LexerLeaf.Scanners.VendorEnd

-- @ref LLP 0002.003.001#8-the-s6-pilot — explicit prefix observations strengthen the frozen vendor summary for source replay.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Simple Scanners Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 30000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def vendorWeb (a : EntryInput) (m : Mem) (start limit : Nat) : Bool :=
  (start+8 < limit) && byteAt a m start == 45 && byteAt a m (start+1) == 119 &&
  byteAt a m (start+2) == 101 && byteAt a m (start+3) == 98 && byteAt a m (start+4) == 107 &&
  byteAt a m (start+5) == 105 && byteAt a m (start+6) == 116 && byteAt a m (start+7) == 45

def vendorApple (a : EntryInput) (m : Mem) (start limit : Nat) : Bool :=
  (start+7 < limit) && byteAt a m start == 45 && byteAt a m (start+1) == 97 &&
  byteAt a m (start+2) == 112 && byteAt a m (start+3) == 112 && byteAt a m (start+4) == 108 &&
  byteAt a m (start+5) == 101 && byteAt a m (start+6) == 45

def vendorExact (a : EntryInput) (m : Mem) (start limit : Nat) : Bool :=
  (start+7 < limit) && byteAt a m start == 45 && byteAt a m (start+1) == 101 &&
  byteAt a m (start+2) == 120 && byteAt a m (start+3) == 97 && byteAt a m (start+4) == 99 &&
  byteAt a m (start+5) == 116 && byteAt a m (start+6) == 45

def vendorPrefix (a : EntryInput) (m : Mem) (start limit : Nat) : Nat :=
  if vendorExact a m start limit then 7 else if vendorApple a m start limit then 7 else if vendorWeb a m start limit then 8 else 0

def vendorRejected (a : EntryInput) (m : Mem) (start limit : Nat) : Bool :=
  vendorPrefix a m start limit == 0 || !letterByte (byteAt a m (start+vendorPrefix a m start limit))

def VendorBeforeMeaning (a : EntryInput) (m : Mem) (start limit : Nat) (env : Env) (flow : Symbolic.Flow) : Prop :=
  flow = (if vendorRejected a m start limit then .returned [u64 start] else .normal) ∧
  (flow = .normal → HasEnv env (vendorReadyEnv start limit (vendorPrefix a m start limit)))

macro "vendor_joint_fail" s:ident : tactic => `(tactic| (
  first | omega | (
  refine ⟨_,.returned [u64 $s],(by vendor_before_eq),Or.inl rfl,?_,?_⟩
  · try simp only [Nat.add_zero] at *
    simp (disch := omega) [*,vendorRejected,vendorPrefix,vendorWeb,vendorApple,vendorExact,letterByte,byteAt]
  · intro impossible; cases impossible)))

macro "vendor_joint_ok" p:num : tactic => `(tactic| (
  first | omega | (
  refine ⟨_,.normal,(by vendor_before_eq),Or.inr ⟨$p,(by decide),(by omega),?_,rfl,?_⟩,?_,?_⟩
  · simp [*,letterByte,byteAt]
  · intro pair hp
    simp only [vendorReadyEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
    rcases hp with hp | hp | hp | hp | hp <;> subst pair <;> simp [Symbolic.read,List.find?,Option.toExcept,u64]
  · try simp only [Nat.add_zero] at *
    simp (disch := omega) [*,vendorRejected,vendorPrefix,vendorWeb,vendorApple,vendorExact,letterByte,byteAt]
  · intro _ pair hp
    try simp only [Nat.add_zero] at *
    simp (disch := omega) [*,vendorPrefix,vendorWeb,vendorApple,vendorExact,byteAt] at hp
    simp only [vendorReadyEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
    rcases hp with hp | hp | hp | hp | hp <;> subst pair <;> simp [Symbolic.read,List.find?,Option.toExcept,u64])))
end S6.Pilot
