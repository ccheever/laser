import Validator.Showcase.LexerCore.RootSplit.Contracts
import Validator.Showcase.LexerCore.Rules.FrameLayout
import Validator.Showcase.LexerCore.Rules.Arithmetic
import Validator.Showcase.LexerCore.StateFacts

/-!
[inferred] Recover the canonical raw entry without assuming initialized writable storage.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — raw contractual root entry.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Init
open Hoare Hoare.CoreRules
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000

abbrev fn := LaserFragment.fn_935

def frame (a : EntryInput) : Frame :=
  ⟨fn.name, indexedBindings fn.locals, entryBuffers lexerS3 a, fn.results⟩
def state (a : EntryInput) (m : Mem) : State :=
  { mem := m, initialized := entryInitialized lexerS3 a,
    nextCell := fn.locals.length,
    cells := fun k => if k = 1 then some (u64 a.tokenCapacity)
      else if k = 0 then some (u64 a.n) else none }
def config (a : EntryInput) (m : Mem) : Config :=
  ⟨state a m, frame a, [.stmt fn.body], []⟩

theorem allocation : allocatedBindings 0 fn.locals = indexedBindings fn.locals := by rfl

theorem entry_config (h : entryStart lexerS3 a m = .ok c) : c = config a m := by
  have alloc := allocate_frame_eq fn ({ mem := m, initialized := entryInitialized lexerS3 a } : State)
    (by decide) (by decide) (by decide)
  rw [allocation] at alloc
  unfold entryStart startChecked at h
  rw [lexerS3_programContract.1] at h
  simp only [Bind.bind, Except.bind] at h
  change start lexerS3 "lex_spans" [("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)]
    (entryBuffers lexerS3 a) m (entryInitialized lexerS3 a) = .ok c at h
  unfold start at h
  have lookup : lexerS3.function "lex_spans" = .ok fn := rfl
  rw [lookup] at h
  simp only [Bind.bind, Except.bind] at h
  split at h
  · contradiction
  · rw [alloc] at h
    have hn : (frame a).binding "n@4773" = .ok ⟨fn.locals[0],0,0⟩ := rfl
    have hc : (frame a).binding "tok_cap@4807" = .ok ⟨fn.locals[1],1,1⟩ := rfl
    simp only [Bind.bind, Except.bind] at h
    change (do
      let s ← ([("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)] : List (Name × Value)).foldlM
        (fun s (n,v) => (frame a).write s n v)
        ({ mem := m, initialized := entryInitialized lexerS3 a, nextCell := fn.locals.length } : State)
      for param in fn.params do
        match param with
        | .value n => discard ((frame a).read s n)
        | .inout ns => for n in ns do discard ((frame a).read s n)
        | .buffer spec =>
          let b ← (frame a).buffer spec.name
          if b.layout != spec.layout || b.writable != spec.writable then throw "entry buffer mode/layout"
      pure ({ state := s, frame := frame a, todo := [.stmt fn.body] } : Config)) = .ok c at h
    have params : fn.params = [.buffer ⟨"b","u8",false⟩,.value "n@4773",
        .buffer ⟨"toks","Token",true⟩,.value "tok_cap@4807",
        .buffer ⟨"refs","Refusal",true⟩,.buffer ⟨"levels","Level",true⟩,
        .buffer ⟨"saved","Level",true⟩] := rfl
    have bn : (frame a).buffer "b" = .ok ⟨"b","b",.source,a.source,a.n+64,"u8",false⟩ := rfl
    have bt : (frame a).buffer "toks" = .ok ⟨"toks","toks",.tokens,a.tokens,a.tokenCapacity,"Token",true⟩ := rfl
    have br : (frame a).buffer "refs" = .ok ⟨"refs","refs",.refusals,a.refusals,20,"Refusal",true⟩ := rfl
    have bl : (frame a).buffer "levels" = .ok ⟨"levels","levels",.levels,a.scratch,5793,"Level",true⟩ := rfl
    have bs : (frame a).buffer "saved" = .ok ⟨"saved","saved",.saved,savedBase a,5793,"Level",true⟩ := rfl
    simp only [List.foldlM,Frame.write,hn,hc,Ty.accepts,u64,Width.bits,
      Bind.bind,Except.bind,Pure.pure,Except.pure,params,List.forIn_cons,List.forIn_nil,
      bn,bt,br,bl,bs,Bool.false_or,Bool.false_eq_true,↓reduceIte,
      Frame.read,State.setCell] at h
    have cells : (fun k : Nat => if k = 1 then some (u64 a.tokenCapacity) else
        if k = 0 then some (u64 a.n) else none) =
        (state a m).cells := rfl
    exact (Except.ok.inj h).symm

#print axioms entry_config
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Init
