import SDscan.Split.InlineIdent.Scalar.Read
import SDscan.Split.InlineIdent.Scalar.RegisterFrame

/-! [inferred] Five unsigned input bands cover the scalar hyphen lookahead.
-- @ref LLP 0002.003#34-producers — check short actual paths rather than a whole computed trace.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def scalarLetterCode : Array Instr := inline_code% 1 3428 15
def atScalarLetter (index : Nat) : Instr := scalarLetterCode[index-3428]?.getD (.branch false 0)
def scalarLetterPlan : Nat → List Nat
  | 0 => [3428,3429,3430,3432,3433,3434,3435,3437,3438]
  | 1 => [3428,3429,3430,3431,3432,3437,3440,3442]
  | 2 => [3428,3429,3430,3431,3432,3433,3434,3435,3437,3438]
  | 3 => [3428,3429,3430,3431,3432,3433,3434,3435,3436,3437,3440,3442]
  | _ => [3428,3429,3430,3431,3432,3433,3434,3435,3436,3437,3438]

def scalarLetterLower (band : Nat) : Nat := [0,65,91,97,123][band]?.getD 0
def scalarLetterUpper (band : Nat) : Nat := [65,91,97,123,18446744073709551616][band]?.getD 0
def ScalarLetterGuard (value : Addr) (band : Nat) : Prop :=
  scalarLetterLower band ≤ value.toNat ∧ value.toNat < scalarLetterUpper band
def scalarLetterAccepts (band : Nat) : Bool := decide (band = 1 ∨ band = 3)
def scalarLetterStop (band : Nat) : Nat := if scalarLetterAccepts band then 3443 else 3446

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

theorem scalar_letter_pin : (sourceCode.toList.drop 68).take 15 = scalarLetterCode.toList := by decide +kernel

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
    (r : Fin 31) (different : r.val ≠ 0) :
    (Lower.execList ((scalarLetterPlan band).map atScalarLetter) s).x r = s.x r := by
  have checked : ∀ number : Fin 5,
      ((scalarLetterPlan number.val).map atScalarLetter).all (scalarFrameCheck [0]) = true := by decide +kernel
  exact scalar_frame_list [0] _ (List.all_eq_true.mp (checked ⟨band,bound⟩)) s r (by simp [different])

structure ScalarLetterState where
  pc : Addr
  zero : Addr
  byte : Addr
  flags : Arm64.Flags
  deriving DecidableEq

def scalarLetterProject (s : Arm64.State) : ScalarLetterState := ⟨s.pc,s.x 0,s.x 4,s.flags⟩
def scalarLetterStep (index : Nat) (s : ScalarLetterState) : ScalarLetterState :=
  match index with
  | 3428 => {s with pc := s.pc+4,zero := 65}
  | 3429 => {s with pc := s.pc+4,flags := SShape.Split.Values.Asm.cmpFlags s.zero s.byte}
  | 3430 | 3435 => {s with pc := if Arm64.condition s.flags 8 then s.pc+8 else s.pc+4}
  | 3431 => {s with pc := s.pc+4,flags := SShape.Split.Values.Asm.cmpFlags s.byte 90}
  | 3432 => {s with pc := if Arm64.condition s.flags 9 then s.pc+20 else s.pc+4}
  | 3433 => {s with pc := s.pc+4,zero := 97}
  | 3434 => {s with pc := s.pc+4,flags := SShape.Split.Values.Asm.cmpFlags s.zero s.byte}
  | 3436 => {s with pc := s.pc+4,flags := SShape.Split.Values.Asm.cmpFlags s.byte 122}
  | 3437 => {s with pc := if Arm64.condition s.flags 9 then s.pc+12 else s.pc+4}
  | 3438 => {s with pc := s.pc+32}
  | 3439 | 3442 => {s with pc := s.pc+4}
  | 3440 => {s with pc := s.pc+8}
  | _ => {s with pc := s.pc+20}

theorem scalar_letter_project_step (index : Fin 15) (s : Arm64.State) :
    scalarLetterProject (Arm64.exec (atScalarLetter (3428+index.val)) s) =
      scalarLetterStep (3428+index.val) (scalarLetterProject s) := by
  rcases index with ⟨index,bound⟩
  have cases : index = 0 ∨ index = 1 ∨ index = 2 ∨ index = 3 ∨ index = 4 ∨
      index = 5 ∨ index = 6 ∨ index = 7 ∨ index = 8 ∨ index = 9 ∨ index = 10 ∨
      index = 11 ∨ index = 12 ∨ index = 13 ∨ index = 14 := by omega
  rcases cases with rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl
  all_goals
    simp [atScalarLetter,scalarLetterCode,scalarLetterProject,scalarLetterStep,
      SShape.Split.Values.Asm.constant_r,SShape.Split.Values.Asm.cmp_reg_bits,
      SShape.Split.Values.Asm.cmp_imm_bits,SShape.Split.Values.Asm.branch_cond,
      SShape.Split.Values.Asm.branch_false,Arm64.execAdd,Arm64.execMoveWide,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,Arm64.operand,Arm64.shift,
      SShape.Split.Values.Asm.cmpFlags,Arm64.State.readX,Arm64.State.writeX,
      show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl]

def scalarLetterRun : List Nat → ScalarLetterState → ScalarLetterState
  | [],s => s
  | index::rest,s => scalarLetterRun rest (scalarLetterStep index s)
def ScalarLetterFollows (base : Addr) : List Nat → ScalarLetterState → Prop
  | [],_ => True
  | index::rest,s => s.pc = base+BitVec.ofNat 64 (4*index) ∧
      ScalarLetterFollows base rest (scalarLetterStep index s)

theorem scalar_letter_project_run (indices : List Nat) (s : Arm64.State)
    (bounds : ∀ index ∈ indices, 3428 ≤ index ∧ index < 3443) :
    scalarLetterProject (Lower.execList (indices.map atScalarLetter) s) =
      scalarLetterRun indices (scalarLetterProject s) := by
  induction indices generalizing s with
  | nil => rfl
  | cons index rest ih =>
    obtain ⟨lo,hi⟩ := bounds index (List.mem_cons_self ..)
    have step := scalar_letter_project_step ⟨index-3428,by omega⟩ s
    have position : 3428+(index-3428) = index := by omega
    rw [position] at step
    rw [List.map_cons,Lower.execList_cons,ih _ (fun j h => bounds j (List.mem_cons_of_mem index h)),step]
    rfl

theorem scalar_letter_project_follows (indices : List Nat) (base : Addr) (s : Arm64.State)
    (bounds : ∀ index ∈ indices, 3428 ≤ index ∧ index < 3443)
    (follows : ScalarLetterFollows base indices (scalarLetterProject s)) :
    Follows atScalarLetter base indices s := by
  induction indices generalizing s with
  | nil => trivial
  | cons index rest ih =>
    obtain ⟨lo,hi⟩ := bounds index (List.mem_cons_self ..)
    have step := scalar_letter_project_step ⟨index-3428,by omega⟩ s
    have position : 3428+(index-3428) = index := by omega
    rw [position] at step
    exact ⟨follows.1,ih _ (fun j h => bounds j (List.mem_cons_of_mem index h)) (by rw [step]; exact follows.2)⟩

theorem scalar_letter_tiny_paths (band : Nat) (bound : band < 5) (base : Addr) (s : ScalarLetterState)
    (guard : ScalarLetterGuard s.byte band) (pc : s.pc = base+13712) :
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
    (guard : ScalarLetterGuard (s.x 4) band) (pc : s.pc = base+13712) :
    Follows atScalarLetter base (scalarLetterPlan band) s ∧
      (Lower.execList ((scalarLetterPlan band).map atScalarLetter) s).pc =
        base+BitVec.ofNat 64 (4*scalarLetterStop band) := by
  have facts := scalar_letter_tiny_paths band bound base (scalarLetterProject s) guard pc
  have bounds : ∀ index ∈ scalarLetterPlan band, 3428 ≤ index ∧ index < 3443 := by
    have checked : ∀ band : Fin 5, ∀ index ∈ scalarLetterPlan band.val, 3428 ≤ index ∧ index < 3443 := by decide +kernel
    exact checked ⟨band,bound⟩
  refine ⟨scalar_letter_project_follows _ base s bounds facts.1,?_⟩
  have result := congrArg ScalarLetterState.pc (scalar_letter_project_run _ s bounds)
  exact result.trans facts.2

#print axioms scalar_letter_paths
end SDscan.Split.InlineIdent
