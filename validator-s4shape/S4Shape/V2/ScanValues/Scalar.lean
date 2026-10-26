import S4Shape.V2.ScanValues.ReturnSites
import Validator.Showcase.LexerCore.ScanCommit.Prepare

-- @ref LLP 0002.003#118-s4-the-route — evaluate the literal classification/seen continuation against S3's proved scalar certificates.
namespace S4Shape.V2.ScanValues
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

abbrev commitKeep := ScanSplit.Commit.keep

def classification : Stmt := subtree shapeScan.body "RLBRLRLR".toList
def increment : Stmt := subtree shapeScan.body "RLBRLRR".toList
def seenSetup : Stmt := subtree shapeScan.body "RLBRRL".toList

theorem classification_shape : classification =
    .seq
      (.ite (.seq .skip .skip)
        (.binary .eq .unsigned (.local "s@1319.seen") (.lit (u64 0)))
        (.seq .skip (.assign "s@1319.first" (.local "kind@1773"))) .skip)
      (.ite (.seq .skip .skip)
        (.binary .eq .unsigned (.local "s@1319.seen") (.lit (u64 1)))
        (.seq .skip (.assign "s@1319.second" (.local "kind@1773"))) .skip) := rfl

theorem increment_shape : increment = .seq .skip
    (.seq .skip (.guard (.safe .add .unsigned (.local "s@1319.seen") (.lit (u64 1))
      0 9007199254740991) ⟨"lexer.lsr",184,5,[]⟩ "E_OVERFLOW")) := rfl

theorem seen_setup_shape : seenSetup =
    .seq
      (.seq (.assign "s@1319.seen" (.binary .add .unsigned (.local "s@1319.seen") (.lit (u64 1))))
        (.seq .skip .skip))
      (.seq .skip (.seq .skip .skip)) := rfl

@[simp] theorem first_decl : shapeScan.locals.find? (fun d => decide (d.name = "s@1319.first")) =
    some ⟨"s@1319.first",.int .w32 .unsigned .machine,"s@1319"⟩ := rfl
@[simp] theorem second_decl : shapeScan.locals.find? (fun d => decide (d.name = "s@1319.second")) =
    some ⟨"s@1319.second",.int .w32 .unsigned .machine,"s@1319"⟩ := rfl
@[simp] theorem seen_decl : shapeScan.locals.find? (fun d => decide (d.name = "s@1319.seen")) =
    some ⟨"s@1319.seen",.int .w64 .unsigned .size,"s@1319"⟩ := rfl

def classInput (seen kind : Nat) (env : Symbolic.Env) : Symbolic.Env :=
  [("s@1319.seen",u64 seen),("kind@1773",u32 kind)] ++ env

def classEnv (seen kind : Nat) (env : Symbolic.Env) : Symbolic.Env :=
  let e := if seen = 0 then ("s@1319.first",u32 kind)::classInput seen kind env
    else classInput seen kind env
  if seen = 1 then ("s@1319.second",u32 kind)::e else e

/-- Only this two-conditional literal block is reduced. The four branch cases
include seen > 1, so later tokens preserve both recovery kinds. -/
theorem classification_exec (seen kind : Nat) (env : Symbolic.Env) (bound : seen < 2^64) :
    Symbolic.exec shapeScan.locals commitKeep noLengths (classInput seen kind env) classification =
      .ok (classEnv seen kind env,none) := by
  have prop0 : (BitVec.ofNat 64 seen = 0#64) ↔ seen = 0 := by
    rw [←BitVec.toNat_inj]
    simp [BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound]
  have prop1 : (BitVec.ofNat 64 seen = 1#64) ↔ seen = 1 := by
    rw [←BitVec.toNat_inj]
    simp [BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound]
  rw [classification_shape]
  by_cases zero : seen = 0 <;> by_cases one : seen = 1 <;>
    simp [Symbolic.exec,Symbolic.eval,classInput,classEnv,read_cons,commitKeep,
      ScanSplit.Commit.keep,Scan.scanKeep,Scan.scanReadonly,u64,u32,unsigned_eq,
      prop0,prop1,zero,one,Ty.accepts,BEq.beq,instBEqWidth.beq,Width.ctorIdx,Value.asBool,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem increment_exec (env : Symbolic.Env) (seen : Nat)
    (readSeen : Symbolic.read env "s@1319.seen" = .ok (u64 seen))
    (bound : seen+1 ≤ 9007199254740991) :
    Symbolic.exec shapeScan.locals commitKeep noLengths env increment = .ok (env,none) := by
  rw [increment_shape]
  have safe := safe_size_add seen 1 bound
  simp [Symbolic.exec,Symbolic.eval,readSeen,u64,safe,Value.asBool,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem seen_setup_exec (env : Symbolic.Env) (seen : Nat)
    (readSeen : Symbolic.read env "s@1319.seen" = .ok (u64 seen)) :
    Symbolic.exec shapeScan.locals commitKeep noLengths env seenSetup =
      .ok (("s@1319.seen",u64 (seen+1))::env,none) := by
  rw [seen_setup_shape]
  simp [Symbolic.exec,Symbolic.eval,readSeen,commitKeep,ScanSplit.Commit.keep,
    Scan.scanKeep,Scan.scanReadonly,u64,unsigned_add,Width.bits,←BitVec.ofNat_add,
    Ty.accepts,BEq.beq,instBEqWidth.beq,Width.ctorIdx,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem class_reads (s : LexState) (kind : Nat) (extra : Symbolic.Env) :
    ∀ nv ∈ (ScanSplit.Commit.classified s kind).values "s@1319",
      Symbolic.read (classEnv s.seen kind (s.values "s@1319" ++ extra)) nv.1 = .ok nv.2 := by
  intro nv member
  by_cases zero : s.seen = 0 <;> by_cases one : s.seen = 1 <;>
    simp [ScanSplit.Commit.classified,LexState.values,zero,one] at member <;>
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
    simp [classEnv,classInput,LexState.values,read_cons,zero,one]

private theorem frozen_class_reads (s : LexState) (kind : Nat) :
    ∀ nv ∈ (ScanSplit.Commit.classified s kind).values "s@1319",
      Symbolic.read (ScanSplit.Commit.classEnv s.seen kind (s.values "s@1319")) nv.1 = .ok nv.2 := by
  intro nv member
  by_cases zero : s.seen = 0 <;> by_cases one : s.seen = 1 <;>
    simp [ScanSplit.Commit.classified,LexState.values,zero,one] at member <;>
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
    simp [ScanSplit.Commit.classEnv,ScanSplit.Commit.firstEnv,ScanSplit.Commit.classInput,
      LexState.values,read_cons,zero,one]

/-- Both selected blocks execute in the real, independently allocated frames.
The post-state bundle is identical for every seen count, including counts > 1.
Only the initialized input reads of this local block are required. -/
theorem classification_pair (af av : EntryInput) (c d : Config) (s : LexState) (kind : Nat)
    (liveF : LiveFrame LaserFragment.fn_934 c) (liveV : LiveFrame shapeScan d)
    (inputsF : Agrees c.frame c.state (ScanSplit.Commit.classInput s.seen kind (s.values "s@1319")))
    (inputsV : Agrees d.frame d.state (classInput s.seen kind (s.values "s@1319")))
    (bound : s.seen < 2^64) :
    ∃ t u, Checked lexerS3 af ScanSplit.classification c .normal [] t ∧
      Checked shapeProgram av classification d .normal [] u ∧
      Inputs t ((ScanSplit.Commit.classified s kind).values "s@1319") ∧
      Inputs u ((ScanSplit.Commit.classified s kind).values "s@1319") ∧
      t.frame = c.frame ∧ u.frame = d.frame := by
  obtain ⟨t,checkedF,frameF,effectF,agreeF⟩ := Symbolic.exec_sound lexerS3 af ScanSplit.classification
    c liveF.shape liveF.distinct inputsF (noLengths_sound _ _)
    (ScanSplit.Commit.classification_exec s.seen kind (s.values "s@1319") bound)
  obtain ⟨u,checkedV,frameV,effectV,agreeV⟩ := Symbolic.exec_sound shapeProgram av classification
    d liveV.shape liveV.distinct inputsV (noLengths_sound _ _)
    (classification_exec s.seen kind (s.values "s@1319") bound)
  exact ⟨t,u,checkedF,checkedV,inputs_of_agrees agreeF (frozen_class_reads s kind),
    inputs_of_agrees agreeV (class_reads s kind []),frameF,frameV⟩

#print axioms classification_exec
#print axioms increment_exec
#print axioms seen_setup_exec
#print axioms classification_pair
end S4Shape.V2.ScanValues

