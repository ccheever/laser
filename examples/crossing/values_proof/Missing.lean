-- Two left words and one right word. Even against the caller's new
-- dispatch spec, omitting the left clip changes the eventual status.
namespace Missing
open Laser.Values Caller
set_option maxRecDepth 8000
set_option maxHeartbeats 5000000

def parent : Arg := ⟨0,3,0⟩
def children : List Window := [⟨0,2⟩,⟨2,1⟩]
def data : Heap := ⟨fun p => if p = 16 then 1 else 0,[]⟩

theorem mismatch : ¬ Direct.ConnectedTo (Split.spec false true) := by
  have atCall : Direct.caller 3 (fun _ => 2) = .enter children := by decide +kernel
  have expected : Split.spec false true 3 (fun _ => 2) = .enter children := by decide +kernel
  have observed : Refute.both Direct.trial (args parent children) data (fun _ => 0) =
      (some (1,[(16,3),(0,11)]),some (0,[(16,3),(0,11)])) := by decide +kernel
  rintro ⟨_,_,_,_,code,image,all⟩
  have run := all parent (by unfold Arg.valid; decide) (fun _ => 2) data (fun _ => 0) false
  rw [show parent.len = 3 from rfl,atCall,expected] at run
  unfold meets returns at run
  have same := Refute.projects _ _ _ _ _ _ _ run
  unfold Refute.both at observed
  rw [image] at observed
  simp only [Option.bind_eq_bind,Option.bind_some] at observed
  rw [same] at observed
  have bad := (congrArg Prod.fst observed).symm.trans (congrArg Prod.snd observed)
  exact (by decide : (some (1,[(16,3),(0,11)]) : Option Refute.Visible) ≠ some (0,[(16,3),(0,11)])) bad

end Missing
