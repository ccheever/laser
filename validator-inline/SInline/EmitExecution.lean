import SInline.Stores
import S4Shape.EmitRuns

-- @ref LLP 0002.003#118-s4-the-route — a single symbolic source witness serves body and full-call instantiations.
namespace SInline.Emit
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open Showcase.FragmentV1.Lexer.Simple S4Shape.EmitProof

def sourceAtom (a : EntryInput) := ControlLift.lift (storeAtom (tokenLookup a) (tokenLengths a))

theorem noReturn (a : EntryInput) : ∀ env stmt env' values, (sourceAtom a) env stmt ≠ .ok (env',.returned values) := by
    intro env stmt env' values impossible
    obtain ⟨⟨result,exit⟩,atomic,impossible⟩ := bind_ok.mp impossible
    cases stmt <;> simp only [storeAtom] at atomic
    all_goals first
      | contradiction
      | skip
    case store buffer index field expression check =>
      obtain ⟨_,_,atomic⟩ := bind_ok.mp atomic
      obtain ⟨_,_,atomic⟩ := bind_ok.mp atomic
      obtain ⟨⟨b,fld,addr⟩,_,atomic⟩ := bind_ok.mp atomic
      obtain ⟨v,_,atomic⟩ := bind_ok.mp atomic
      by_cases typed : fld.ty.accepts v = true <;> simp [typed] at atomic
      cases atomic
      cases impossible
    case checkAccess buffer index fields write check =>
      cases fields with
      | nil => contradiction
      | cons field rest =>
        cases rest with
        | cons => contradiction
        | nil =>
          cases write with
          | false => contradiction
          | true =>
            obtain ⟨_,_,atomic⟩ := bind_ok.mp atomic
            obtain ⟨_,_,atomic⟩ := bind_ok.mp atomic
            obtain ⟨_,_,atomic⟩ := bind_ok.mp atomic
            cases atomic
            cases impossible

theorem source_execution (a : EntryInput) (before : State) (s : LexState)
    (kind begin finish col available : Nat) (bounds : EmitBounds a s kind begin finish col available) :
    ∃ env, execTrackedControl (sourceAtom a) flatLocals emitProtected (tokenLengths a)
      (emitEnv kind begin finish col s,before) flatCode =
        .ok ((env,flatModel a before s kind begin finish col),.returned []) ∧
      EnvInputs env (({s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)}).values "s@989") := by
  rcases bounds with ⟨hn,hcap,bounded,credit,hkind,hbegin,hfinish,hcol,hroom,havailable⟩
  obtain ⟨env,run,envInputs⟩ := flat_exec a before s kind begin finish col available hn hcap bounded credit
    hkind hbegin hfinish hcol hroom havailable
  exact ⟨env,ControlLift.execution _ _ _ _ _ _ _ _ (by simp [ControlLift.supported,flatCode,block]) run,envInputs⟩

#print axioms source_execution
end SInline.Emit
