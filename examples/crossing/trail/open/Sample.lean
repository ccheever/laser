-- @ref LLP 0049.017.011#checking-the-consumer-once
import Application
namespace Sequence
open ArmBlock Laser.Portable
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000

-- The output contains zero, but no input or edit cell exists yet.
def empty : Memory := fun p => if p = 12288 then some 0 else none

theorem initial : owns empty 3 0 := by
  refine ⟨?_,rfl,by decide,by decide,?_⟩
  · intro p x h
    unfold empty at h
    split at h
    · subst p; unfold bank; decide
    · contradiction
  · intro j hj; omega

def first : Batch := ⟨[8,9,10,10,7,4],5,3,[(8192,8),(8196,9),(8200,10),(8200,7)],27⟩
def hot : Batch := ⟨[7,42,42,43,43,9],6,1,[(8200,42),(8200,43)],9⟩
def drain : Batch := ⟨[8,8,8,1,1],5,0,[(8192,8),(8192,1)],0⟩
def idle : Batch := ⟨[],0,0,[],0⟩
def fill : Batch := ⟨[5,6,6,7],4,2,[(8192,5),(8196,6),(8196,7)],14⟩
def visits := [first,hot,drain,idle,fill]

theorem quoted : accepted empty 3 0 visits = true := by decide +kernel

-- A final-memory comparison alone misses the removed first append.
def lost := {hot with edits := [(8200,43)]}
theorem different :
    finish (finish empty first) lost = finish (finish empty first) hot ∧
    accepted empty 3 0 [first,lost] = false ∧
    accepted empty 3 0 [first,{hot with price := 8}] = false ∧
    accepted empty 3 0 [first,{hot with consumed := 5}] = false := by
  refine ⟨?_,by decide +kernel,by decide +kernel,by decide +kernel⟩
  funext p
  by_cases h : p = 8200 <;>
    simp [finish,published,lost,hot,Wide.publish,Edit.replay,Edit.pairW,applyWrites,update,h]

theorem mixed (a b : Provider) : History empty 3 0 [a,b,a,b,b] visits :=
  replay (by decide) initial _ _ rfl quoted

-- The invalid count is caught even when there is no readable storage.
def refuses (p : Provider) :=
  ∃ t, Link.Recorded p.binding.caller p.binding.entries 16384 bank
      ⟨start 4 3 0,fun _ => none,16400,none⟩ t [[],[]] ∧
    t.mem 12288 = some 4294967295 ∧ t.mem 12292 = some 4294967295 ∧
    t.mem 12296 = some 4294967295 ∧
    ∀ q, q ≠ 12288 → q ≠ 12292 → q ≠ 12296 → t.mem q = none

open Trail Trail.Feed Trail.Feed.Charge in
theorem invalid (p : Provider) : refuses p := by
  letI := p.binding
  letI := p.readerOK
  letI := p.sites
  letI := p.path
  let e : Env := ⟨writer.origin,fun _ => none,12288⟩
  have slot : Slot e :=
    ⟨rfl,show 12288%8 = 0 by decide,show 12288+8 ≤ _ by decide,
      .inl (Nat.le_trans (show 12288+8 ≤ 16400 by decide) p.text.1),.inl (Nat.le_trans (show 12288+8 ≤ 16400 by decide) p.text.2)⟩
  have text : offCode 12296 4 :=
    ⟨.inl (Nat.le_trans (by decide) p.text.1),.inl (Nat.le_trans (by decide) p.text.2)⟩
  exact rejected (a:=⟨4096,0,8192,3⟩) (s:=start 4 3 0) (base:=16384) (area:=bank) (n:=4)
    ⟨rfl,rfl,rfl,rfl,rfl,rfl⟩ rfl ⟨by decide,by decide⟩ (by decide) (by decide)
    (show 12288+16 ≤ _ by decide) slot text (.inr (by decide)) p.room
    (fun _ _ h => by contradiction) (show bank 12288 ∧ bank 12292 ∧ bank 12296 by unfold bank; decide)

#print axioms invalid
#print axioms mixed
#print axioms different
end Sequence
