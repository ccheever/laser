import SDscan.Split.InlineIdent.ScalarHelper.Read
import SDscan.Split.InlineIdent.Scalar.RegisterFrame

/-! [inferred] Five unsigned input bands cover the scalar hyphen lookahead.
-- @ref LLP 0002.003#34-producers — check short actual paths rather than a whole computed trace.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def scalarLetterCode : Array Instr := inline_code% 0 1870 16
def atScalarLetter (index : Nat) : Instr := scalarLetterCode[index-1870]?.getD (.branch false 0)
def scalarLetterPlan : Nat → List Nat
  | 0 => [1870,1871,1872,1874,1875,1876,1877,1879,1880,1881]
  | 1 => [1870,1871,1872,1873,1874,1879,1880,1883,1885]
  | 2 => [1870,1871,1872,1873,1874,1875,1876,1877,1879,1880,1881]
  | 3 => [1870,1871,1872,1873,1874,1875,1876,1877,1878,1879,1880,1883,1885]
  | _ => [1870,1871,1872,1873,1874,1875,1876,1877,1878,1879,1880,1881]

def scalarLetterLower (band : Nat) : Nat := [0,65,91,97,123][band]?.getD 0
def scalarLetterUpper (band : Nat) : Nat := [65,91,97,123,18446744073709551616][band]?.getD 0
def ScalarLetterGuard (value : Addr) (band : Nat) : Prop :=
  scalarLetterLower band ≤ value.toNat ∧ value.toNat < scalarLetterUpper band
def scalarLetterAccepts (band : Nat) : Bool := decide (band = 1 ∨ band = 3)
def scalarLetterStop (band : Nat) : Nat := if scalarLetterAccepts band then 1886 else 1889

def scalarLetterChoose (value : Addr) : Nat :=
  if value.toNat < 65 then 0 else if value.toNat ≤ 90 then 1 else
  if value.toNat < 97 then 2 else if value.toNat ≤ 122 then 3 else 4

theorem scalar_letter_choose_bound (value : Addr) : scalarLetterChoose value < 5 := by
  unfold scalarLetterChoose
  repeat' first | split | omega

theorem scalar_letter_choose_guard (value : Addr) : ScalarLetterGuard value (scalarLetterChoose value) := by
  unfold scalarLetterChoose
  have small := value.isLt
  repeat' split
  all_goals simp_all [ScalarLetterGuard,scalarLetterLower,scalarLetterUpper]
  all_goals omega

theorem scalar_letter_choose_byte : ∀ byte : Byte,
    scalarLetterAccepts (scalarLetterChoose (byte.setWidth 64)) = Showcase.Spec.letter byte := by decide +kernel

theorem scalar_letter_pin : (sourceCode.toList.drop 38).take 16 = scalarLetterCode.toList := by decide +kernel

theorem scalar_letter_comparisons (value : Addr) (band : Nat) (bound : band < 5)
    (guard : ScalarLetterGuard value band) :
    (value.toNat < 65 ↔ band = 0) ∧ (value.toNat ≤ 90 ↔ band ≤ 1) ∧
    (65 ≤ value.toNat ↔ 0 < band) ∧ (value.toNat < 97 ↔ band ≤ 2) ∧
    (value.toNat ≤ 122 ↔ band ≤ 3) ∧ (97 ≤ value.toNat ↔ 3 ≤ band) := by
  have cases : band = 0 ∨ band = 1 ∨ band = 2 ∨ band = 3 ∨ band = 4 := by omega
  rcases cases with rfl | rfl | rfl | rfl | rfl
  all_goals simp [ScalarLetterGuard,scalarLetterLower,scalarLetterUpper] at guard
  all_goals omega

theorem scalar_letter_frame (band : Nat) (bound : band < 5) (s : Arm64.State)
    (r : Fin 31) (different : r.val ≠ 0) (notOne : r.val ≠ 1) :
    (Lower.execList ((scalarLetterPlan band).map atScalarLetter) s).x r = s.x r := by
  have checked : ∀ number : Fin 5,
      ((scalarLetterPlan number.val).map atScalarLetter).all (scalarFrameCheck [0,1]) = true := by decide +kernel
  exact scalar_frame_list [0,1] _ (List.all_eq_true.mp (checked ⟨band,bound⟩)) s r (by simp [different,notOne])

structure ScalarLetterState where
  pc : Addr
  zero : Addr
  byte : Addr
  flags : Arm64.Flags
  deriving DecidableEq

def scalarLetterProject (s : Arm64.State) : ScalarLetterState := ⟨s.pc,s.x 0,s.x 13,s.flags⟩
def scalarLetterStep (index : Nat) (s : ScalarLetterState) : ScalarLetterState :=
  match index with
  | 1879 => {s with pc := s.pc+4}
  | 1870 => {s with pc := s.pc+4,zero := 65}
  | 1871 => {s with pc := s.pc+4,flags := SShape.Split.Values.Asm.cmpFlags s.zero s.byte}
  | 1872 | 1877 => {s with pc := if Arm64.condition s.flags 8 then s.pc+8 else s.pc+4}
  | 1873 => {s with pc := s.pc+4,flags := SShape.Split.Values.Asm.cmpFlags s.byte 90}
  | 1874 => {s with pc := if Arm64.condition s.flags 9 then s.pc+20 else s.pc+4}
  | 1875 => {s with pc := s.pc+4,zero := 97}
  | 1876 => {s with pc := s.pc+4,flags := SShape.Split.Values.Asm.cmpFlags s.zero s.byte}
  | 1878 => {s with pc := s.pc+4,flags := SShape.Split.Values.Asm.cmpFlags s.byte 122}
  | 1880 => {s with pc := if Arm64.condition s.flags 9 then s.pc+12 else s.pc+4}
  | 1881 => {s with pc := s.pc+32}
  | 1882 | 1885 => {s with pc := s.pc+4}
  | 1883 => {s with pc := s.pc+8}
  | _ => {s with pc := s.pc+20}

theorem scalar_letter_project_step (index : Fin 16) (s : Arm64.State) :
    scalarLetterProject (Arm64.exec (atScalarLetter (1870+index.val)) s) =
      scalarLetterStep (1870+index.val) (scalarLetterProject s) := by
  rcases index with ⟨index,bound⟩
  have cases : index = 0 ∨ index = 1 ∨ index = 2 ∨ index = 3 ∨ index = 4 ∨
      index = 5 ∨ index = 6 ∨ index = 7 ∨ index = 8 ∨ index = 9 ∨ index = 10 ∨
      index = 11 ∨ index = 12 ∨ index = 13 ∨ index = 14 ∨ index = 15 := by omega
  rcases cases with rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl
  all_goals
    simp [atScalarLetter,scalarLetterCode,scalarLetterProject,scalarLetterStep,
      SShape.Split.Values.Asm.constant_r,SShape.Split.Values.Asm.cmp_reg_bits,
      SShape.Split.Values.Asm.cmp_imm_bits,SShape.Split.Values.Asm.branch_cond,
      SShape.Split.Values.Asm.branch_false,Arm64.execAdd,Arm64.execMoveWide,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,Arm64.operand,Arm64.shift,
      SShape.Split.Values.Asm.cmpFlags,Arm64.State.readX,Arm64.State.writeX,
      show (0 : Fin 31).val = 0 from rfl,show (13 : Fin 31).val = 13 from rfl]

def scalarLetterRun : List Nat → ScalarLetterState → ScalarLetterState
  | [],s => s
  | index::rest,s => scalarLetterRun rest (scalarLetterStep index s)
def ScalarLetterFollows (base : Addr) : List Nat → ScalarLetterState → Prop
  | [],_ => True
  | index::rest,s => s.pc = base+BitVec.ofNat 64 (4*index) ∧
      ScalarLetterFollows base rest (scalarLetterStep index s)

theorem scalar_letter_project_run (indices : List Nat) (s : Arm64.State)
    (bounds : ∀ index ∈ indices, 1870 ≤ index ∧ index < 1886) :
    scalarLetterProject (Lower.execList (indices.map atScalarLetter) s) =
      scalarLetterRun indices (scalarLetterProject s) := by
  induction indices generalizing s with
  | nil => rfl
  | cons index rest ih =>
    obtain ⟨lo,hi⟩ := bounds index (List.mem_cons_self ..)
    have step := scalar_letter_project_step ⟨index-1870,by omega⟩ s
    have position : 1870+(index-1870) = index := by omega
    rw [position] at step
    rw [List.map_cons,Lower.execList_cons,ih _ (fun j h => bounds j (List.mem_cons_of_mem index h)),step]
    rfl

theorem scalar_letter_project_follows (indices : List Nat) (base : Addr) (s : Arm64.State)
    (bounds : ∀ index ∈ indices, 1870 ≤ index ∧ index < 1886)
    (follows : ScalarLetterFollows base indices (scalarLetterProject s)) :
    Follows atScalarLetter base indices s := by
  induction indices generalizing s with
  | nil => trivial
  | cons index rest ih =>
    obtain ⟨lo,hi⟩ := bounds index (List.mem_cons_self ..)
    have step := scalar_letter_project_step ⟨index-1870,by omega⟩ s
    have position : 1870+(index-1870) = index := by omega
    rw [position] at step
    exact ⟨follows.1,ih _ (fun j h => bounds j (List.mem_cons_of_mem index h)) (by rw [step]; exact follows.2)⟩

theorem scalar_letter_tiny_paths (band : Nat) (bound : band < 5) (base : Addr) (s : ScalarLetterState)
    (guard : ScalarLetterGuard s.byte band) (pc : s.pc = base+7480) :
    ScalarLetterFollows base (scalarLetterPlan band) s ∧
      (scalarLetterRun (scalarLetterPlan band) s).pc = base+BitVec.ofNat 64 (4*scalarLetterStop band) := by
  have comparisons := scalar_letter_comparisons s.byte band bound guard
  have cases : band = 0 ∨ band = 1 ∨ band = 2 ∨ band = 3 ∨ band = 4 := by omega
  rcases cases with rfl|rfl|rfl|rfl|rfl
  all_goals
    simp [ScalarLetterFollows,scalarLetterRun,scalarLetterStep,scalarLetterPlan,scalarLetterStop,scalarLetterAccepts,
      SShape.Split.Values.Asm.cond8,SShape.Split.Values.Asm.cond9,BitVec.toNat_ofNat,
      pc,BitVec.add_assoc,comparisons.1,comparisons.2.1,comparisons.2.2.1,
      comparisons.2.2.2.1,comparisons.2.2.2.2.1,comparisons.2.2.2.2.2]

theorem scalar_letter_paths (band : Nat) (bound : band < 5) (base : Addr) (s : Arm64.State)
    (guard : ScalarLetterGuard (s.x 13) band) (pc : s.pc = base+7480) :
    Follows atScalarLetter base (scalarLetterPlan band) s ∧
      (Lower.execList ((scalarLetterPlan band).map atScalarLetter) s).pc =
        base+BitVec.ofNat 64 (4*scalarLetterStop band) := by
  have facts := scalar_letter_tiny_paths band bound base (scalarLetterProject s) guard pc
  have bounds : ∀ index ∈ scalarLetterPlan band, 1870 ≤ index ∧ index < 1886 := by
    have checked : ∀ band : Fin 5, ∀ index ∈ scalarLetterPlan band.val, 1870 ≤ index ∧ index < 1886 := by decide +kernel
    exact checked ⟨band,bound⟩
  refine ⟨scalar_letter_project_follows _ base s bounds facts.1,?_⟩
  have result := congrArg ScalarLetterState.pc (scalar_letter_project_run _ s bounds)
  exact result.trans facts.2

#print axioms scalar_letter_paths
end SDscan.Split.InlineIdent.ScalarHelper
