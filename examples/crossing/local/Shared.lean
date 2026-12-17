-- @ref LLP 0049.006#proposal — replay the short routine with the
-- new private entry, then transfer to the actual inlined words.
namespace Shared
open Laser.Values Arm Proof Block
set_option maxRecDepth 8000
set_option maxHeartbeats 6000000

def bridge : Problem := { Direct.trial with
  output := 4
  entry := [(0,.base 0),(1,.base 1),(2,.minlen 0 1 [])] }

theorem body : Claim bridge .all := by
  refine ⟨by decide +kernel, Pairs.code true first, by decide +kernel, ?_⟩
  intro a good heap x flag
  have lv := good.1 0 (.inl rfl)
  have rv := good.1 1 (.inl rfl)
  simp only [bridge, Direct.trial]
  rw [Pairs.source a _ heap lv rv]
  obtain ⟨k,hk⟩ := Nat.exists_eq_add_of_le
    (show 4 ≤ budget [.edit,.edit] a by simp [budget])
  rw [Nat.add_comm] at hk
  rw [hk]
  change ((a 0).len + (a 1).len)*16 + 32 = k + 4 at hk
  let n := min (a 0).len (a 1).len
  have le : n ≤ (a 1).len := Nat.min_le_right _ _
  have bound : n < 2^32 := Nat.lt_of_le_of_lt le rv.1
  have cap : min (a 1).len (2^32-1) = (a 1).len := Nat.min_eq_left (by have := rv.1; omega)
  have start (result : K.Result) (entry : Link) (s : Arm.State)
      (pc : entry = Pairs.head true n)
      (vals : result = Pairs.pairs a n 0 (s.x first.a) (s.x first.b) s.h)
      (ret : s.lr = .outside) (ok : s.ok)
      (pl : s.x 0 = word (a 0).base) (pr : s.x 1 = word (a 1).base)
      (cl : s.x 2 = word n) :
      meets (Pairs.code true first) (Pairs.access a) 4 result k entry s := by
    rw [pc, vals]
    have h := Pairs.machine true first a lv rv n (a 1).len 0 k s
      (by dsimp [n]; omega) (Nat.zero_add _) (fun _ => le)
      (by omega) ret ok pl pr cl (by simp)
    rwa [Nat.min_eq_left le] at h
  dsimp [n] at bound
  simp [Pairs.code,meets,step,State.set,load,put,first,cap,clear bound,isZero bound]
  apply start <;> simp [put,first,Pairs.head,n]

-- The experiment supplies Shared.pins before this file.
theorem change : Evidence bridge Replacement.Direct.trial (bindings bridge pins)
    (propose (image bridge) (image Replacement.Direct.trial) bridge.output) := by
  check_blocks bridge Replacement.Direct.trial pins

theorem verified : Replacement.Direct.AllInputs := Block.transfer body change

theorem connected (routes : Caller.Routes Direct.caller (Split.spec false false)) :
    Replacement.Direct.ConnectedTo (Split.spec false false) := by
  apply Caller.compose verified routes (Split.live false false) (Split.safe false false)
  intro v valid x vs h
  exact (Split.supplies false false v valid x vs h).1

end Shared

-- Explicitly deny even permitted spare reads when either side is
-- empty, and from the last decrement until the normal return.
open Laser.Values Arm Block
theorem noSpare : Guard.emptyEntry Replacement.Direct.trial ∧
    ∀ s : State, s.ok → s.lr = .outside → s.x 2 = 1 →
      meets (image Replacement.Direct.trial) (fun _ _ => False) Replacement.Direct.trial.output (.done (word 1) s.h)
        4 (.target 12) s := by
  unfold Guard.emptyEntry
  generalize defn : image Replacement.Direct.trial = ops
  cbv at defn
  rw [←defn]
  clear defn
  constructor
  · intro a heap x flag va vb zero
    have small : min (a 0).len (a 1).len = 0 := by omega
    have cap : min (a 1).len (2^32-1) = (a 1).len := Nat.min_eq_left (by have := vb.1; omega)
    have clean := Proof.clear (n:=0) (by decide) (x 2)
    simp only [Nat.zero_add] at clean
    simp [initial,Replacement.Direct.trial,meets,load,step,State.set,put,cap,small,clean,
      show word 0 = 0#64 from rfl]
  · intro s ok lr one
    simp [Replacement.Direct.trial,meets,step,State.set,put,ok,lr,one]

-- Two live cursors cannot use the same register. Choose adjacent
-- one-word views with different bases. The equality demanded on both
-- live-ins would force the old base addresses to be identical.
theorem liveConflict : ¬ assigns Shared.bridge Replacement.Direct.trial [(0,0),(1,0)] := by
  intro alias
  let a : Args := fun i => ⟨8*i,1,0⟩
  obtain ⟨y,_,_,_,_,regs⟩ := alias a ⟨fun _ => 0,[]⟩ (fun _ => 0) false
  have eq := (regs (0,0) (by simp)).trans (regs (1,0) (by simp)).symm
  change word 0 = word 8 at eq
  contradiction
