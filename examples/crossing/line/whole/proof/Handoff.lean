-- @ref LLP 0049.019.005#first-eligible-visit
import Sample
namespace Line.Visit.Handoff
open ArmBlock ArmBlock.Trace Laser.Dispatch Laser.Portable
set_option maxHeartbeats 2500000
set_option maxRecDepth 8192

-- A separate certificate for hit. Start with the exact fit output
-- fixture including its ABI publication. Use a distinct text origin.
def memory := { published exactFit 48 48 1176 with origin := 640 }
def args : State :=
  ⟨fun i => [8192,48,48,300,10000][i]?.getD 32768,
   fun _ => ⟨1,2,3,4⟩,⟨true,true⟩,none⟩

def high := location machineLabels "step[4]"
def low := location machineLabels "step[3]"
def window := location machineLabels "Lfound"
def marked : Cut := fun pc _ => labels.contains pc
def nextBlock (post : Trace.Test) := seek words marked post (words.length+1) false
def atWindow : Trace.Test := fun m k s w =>
  decide (k = window ∧ w = [] ∧ s.r 0 = 8192+24*4) &&
    seek words Wide.exit (Wide.returned words 24) (words.length+1) true m k s w
def atLow : Trace.Test := fun m k s w =>
  decide (k = low ∧ w = [] ∧ s.r 0 = 8192+16*4) && nextBlock atWindow m k s w
def atHigh : Trace.Test := fun m k s w =>
  decide (k = high ∧ w = [] ∧ s.r 0 = 8192+16*4) && nextBlock atLow m k s w

-- Stop at the first label, even if the wrong computed edge would
-- eventually fall through the requested one.
theorem route : nextBlock atHigh memory 0 args [] = true := by decide +kernel

example : nextBlock (fun _ k _ _ => decide (k = low)) memory 0 args [] = false ∧
    visit words low (fun _ _ _ _ => true) memory 0 args [] = true := by decide +kernel

theorem tie :
    ∃ pc, Edit.Agrees memory args pc 128 [] 24 ∧
      ∃ a b c t, First words marked false memory 0 args [] high a ∧
        First words marked false memory high a [] low b ∧
        First words marked false memory low b [] window c ∧
        First words Wide.exit true memory window c [] pc t ∧ t.result = some 24 := by
  obtain ⟨_,a,_,one,h⟩ := Trace.sound route
  simp only [atHigh,List.nil_append,Bool.and_eq_true,decide_eq_true_eq] at h
  obtain ⟨⟨rfl,rfl,_⟩,go⟩ := h
  obtain ⟨_,b,_,two,h⟩ := Trace.sound go
  simp only [atLow,List.nil_append,Bool.and_eq_true,decide_eq_true_eq] at h
  obtain ⟨⟨rfl,rfl,_⟩,go⟩ := h
  obtain ⟨_,c,_,three,h⟩ := Trace.sound go
  simp only [atWindow,List.nil_append,Bool.and_eq_true,decide_eq_true_eq] at h
  obtain ⟨⟨rfl,rfl,_⟩,go⟩ := h
  obtain ⟨pc,t,_,last,h⟩ := Trace.sound go
  simp only [Wide.returned,List.nil_append,decide_eq_true_eq] at h
  obtain ⟨rfl,ret,status,res⟩ := h
  refine ⟨pc,?_,a,b,c,t,one,two,three,last,res⟩
  have source : run memory.read 128 (initial args.r params 0) program = .value 24 :=
    by decide +kernel
  refine Edit.connect ?_ rfl rfl rfl (by decide +kernel) ret
    (fun extra => (stable (by rw [source]; rfl) extra).trans source)
    ⟨t,one.run.thenRun (two.run.thenRun (three.run.thenRun last.run)),status,res⟩
  exact ⟨by change 10000%4 = 0; decide,by change 10000+4 ≤ 18446744073709551616; decide,
    by simp⟩

#print axioms tie
end Line.Visit.Handoff
