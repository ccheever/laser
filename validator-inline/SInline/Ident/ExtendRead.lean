import SInline.ExtendSymbolic
import SInline.Ident.ReadExec
import S4Shape.V2.IdentReadExec

-- @ref LLP 0002.003#118-s4-the-route — reuse V2's direct-lookahead symbolic certificate under the inline program and enlarged caller declarations.
namespace SInline.Ident.ExtendRead
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem atom (locals targetLocals : List Local) (declarations : ExtendLocals.Declarations locals targetLocals)
    (readonly : List Name) (a : EntryInput) (m : Mem) (arg dst : Name) (site : Site)
    (fetch : Fetch) (env : Symbolic.Env) (stmt : Stmt) :
    Sound (S4Shape.V2.IdentProof.rangeReadAtom locals readonly a m arg dst site fetch env stmt)
      (Primitive.rangeReadAtom targetLocals readonly a m arg dst site fetch env stmt) := by
  classical
  intro result run
  unfold S4Shape.V2.IdentProof.rangeReadAtom at run
  unfold Primitive.rangeReadAtom
  split at run
  next isCall =>
    rw [if_pos isCall]
    obtain ⟨value,read,step1⟩ := bind_ok.mp run
    simp only [read,Bind.bind,Except.bind]
    cases value with
    | bits width bits =>
      cases width <;> try contradiction
      obtain ⟨decl,found,step2⟩ := bind_ok.mp step1
      have found' : locals.find? (·.name == dst) = some decl := by
        cases actual : locals.find? (·.name == dst) <;> simp_all [Option.toExcept]
      obtain ⟨target,targetFound,ty⟩ := declarations dst decl found'
      simpa only [targetFound,ty,Option.toExcept,Bind.bind,Except.bind,Primitive.nextIndex,S4Shape.V2.IdentProof.nextIndex] using step2
    | _ => contradiction
  next other =>
    rw [if_neg other]
    exact ExtendSymbolic.readAtom locals targetLocals declarations readonly (Simple.sourceLengths a) fetch env stmt _ run

 theorem control (locals targetLocals : List Local) (declarations : ExtendLocals.Declarations locals targetLocals)
    (readonly : List Name) (a : EntryInput) (m : Mem) (arg dst : Name) (site : Site)
    (fetch : Fetch) (stmt : Stmt) (env env' : Symbolic.Env) (out : Flow)
    (run : execControl (S4Shape.V2.IdentProof.rangeReadAtom locals readonly a m arg dst site fetch)
      locals readonly (Simple.sourceLengths a) env stmt = .ok (env',out)) :
    execControl (Primitive.rangeReadAtom targetLocals readonly a m arg dst site fetch)
      targetLocals readonly (Simple.sourceLengths a) env stmt = .ok (env',out) :=
   ExtendSymbolic.control locals targetLocals declarations _ _
     (atom locals targetLocals declarations readonly a m arg dst site fetch)
     readonly (Simple.sourceLengths a) stmt env env' out run

#print axioms atom
#print axioms control
end SInline.Ident.ExtendRead
