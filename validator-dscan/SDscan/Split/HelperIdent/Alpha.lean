import SDscan.Split.HelperIdent.AlphaCases.H
import SDscan.Split.HelperIdent.AlphaCases.G

/-! [inferred] Total scalar letter decisions, connected to actual source and
unchanged target fetches. The finite class choice is a proved total cover.
-- @ref LLP 0002.003#34-producers — compose the received kernel-checked local paths.
-/
namespace SDscan.Split.HelperIdent.Alpha
open Validator Arm64 Showcase Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SShape.Split.Values.MacroPaths
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def helperPlan : Nat → Plan | 0 => pH0 | 1 => pH1 | 2 => pH2 | 3 => pH3 | 4 => pH4 | 5 => pH5 | 6 => pH6 | 7 => pH7 | _ => pH8
def gatePlan : Nat → Plan | 0 => pG0 | 1 => pG1 | 2 => pG2 | 3 => pG3 | 4 => pG4 | 5 => pG5 | 6 => pG6 | 7 => pG7 | _ => pG8
def letterBand (band : Nat) : Bool := decide (band = 3 ∨ band = 7)
def helperStop (band : Nat) : Nat := if letterBand band then 1886 else 1889
def gateStop (band : Nat) : Nat := if letterBand band then 2199 else 2195

theorem helper_summary (band : Nat) (bound : band < 9) (s : Arm64.State) (base : Addr)
    (pc : s.pc = base+7480) (guard : Guard (s.x 13) band) :
    PCs base (helperStop band) (helperPlan band) s ∧ (Lower.execList (instructions (helperPlan band)) s).x 1 = 1 := by
  match band with
  | 0 => exact case_H0 s base pc guard
  | 1 => exact case_H1 s base pc guard
  | 2 => exact case_H2 s base pc guard
  | 3 => exact case_H3 s base pc guard
  | 4 => exact case_H4 s base pc guard
  | 5 => exact case_H5 s base pc guard
  | 6 => exact case_H6 s base pc guard
  | 7 => exact case_H7 s base pc guard
  | 8 => exact case_H8 s base pc guard
  | n+9 => omega

theorem gate_summary (band : Nat) (bound : band < 9) (s : Arm64.State) (base : Addr)
    (pc : s.pc = base+8712) (guard : Guard (s.x 3) band) :
    PCs base (gateStop band) (gatePlan band) s ∧
      (Lower.execList (instructions (gatePlan band)) s).x 4 = if letterBand band then 0 else 1 := by
  match band with
  | 0 => exact case_G0 s base pc guard
  | 1 => exact case_G1 s base pc guard
  | 2 => exact case_G2 s base pc guard
  | 3 => exact case_G3 s base pc guard
  | 4 => exact case_G4 s base pc guard
  | 5 => exact case_G5 s base pc guard
  | 6 => exact case_G6 s base pc guard
  | 7 => exact case_G7 s base pc guard
  | 8 => exact case_G8 s base pc guard
  | n+9 => omega

theorem helper_valid : ∀ band : Fin 9, valid (helperPlan band.val) = true := by decide +kernel
theorem gate_valid : ∀ band : Fin 9, valid (gatePlan band.val) = true := by decide +kernel

theorem byte_letter : ∀ b : Byte, letterBand (choose (b.setWidth 64)) = Spec.letter b := by decide +kernel

 theorem plan_located (image : Image) (plan : Plan) (s : FragmentV1Machine.State) (base : Addr) (stop : Nat)
    (entry : s.entry.input.imageBase = base)
    (valid : ∀ index i, (index,i) ∈ plan → index < image.intentions.length ∧ image.intentions[index]? = some i)
    (pcs : PCs base stop plan s.machine) :
    Word.Located image (instructions plan) s ∧
      (Word.execute (instructions plan) s).machine.pc = base+BitVec.ofNat 64 (4*stop) := by
  induction plan generalizing s with
  | nil => exact ⟨trivial,pcs⟩
  | cons item rest ih =>
    obtain ⟨index,i⟩ := item
    have first := valid index i (List.mem_cons_self)
    have tail := ih (Word.exec i s) entry (fun j other member => valid j other (List.mem_cons_of_mem _ member)) pcs.2
    exact ⟨⟨⟨index,first.1,first.2,by rw [entry]; exact pcs.1⟩,tail.1⟩,tail.2⟩

 theorem source_located (plan : Plan) (checked : valid plan = true)
    (s : FragmentV1Machine.State) (stop : Nat)
    (pcs : PCs s.entry.input.imageBase stop plan s.machine) :
    Word.Located SShape.shapedImage (instructions plan) s ∧
      (Word.execute (instructions plan) s).machine.pc = s.entry.input.imageBase+BitVec.ofNat 64 (4*stop) := by
  apply plan_located SShape.shapedImage plan s s.entry.input.imageBase stop rfl ?_ pcs
  intro index i member
  have found := of_decide_eq_true (List.all_eq_true.mp checked (index,i) member)
  exact ⟨by rw [SShape.DecodeFacts.instruction_count]; exact found.1,by rw [SShape.Lookup.target index found.1,found.2]⟩

 theorem helper_frame : ∀ band : Fin 9,
    (instructions (helperPlan band.val)).all SShape.Split.Values.Scan.readOnly = true ∧
    (instructions (helperPlan band.val)).all (SClean.RegisterPath.keeps 6) = true ∧
    (instructions (helperPlan band.val)).all (SClean.RegisterPath.keeps 10) = true ∧
    (instructions (helperPlan band.val)).all (SClean.RegisterPath.keeps 11) = true := by decide +kernel

#print axioms helper_summary
#print axioms gate_summary
#print axioms byte_letter
end SDscan.Split.HelperIdent.Alpha
