import SInline.ScanCandidateRead
import S4Shape.V2.ScanJoint.ColorPostPoint

-- @ref LLP 0002.003#118-s4-the-route — recover the unchanged scanner formals and live frames from reused read-only interior paths.
namespace SInline.ScanReadEffects
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

 theorem restrict (read : CoreRules.ReadEffect large frame s t) (subset : ∀ name ∈ small, name ∈ large) :
    CoreRules.ReadEffect small frame s t :=
   ⟨⟨read.1.1,read.1.2.1,read.1.2.2.1,rfl,read.1.2.2.2.2.1,
     fun name member => read.1.2.2.2.2.2 name (subset name member)⟩,read.2⟩

 theorem frozen (live : LiveFrame LaserFragment.fn_934 c) (path : ScanProgress.Path lexerS3 a c t)
    (read : CoreRules.ReadEffect readonly c.frame c.state t.state)
    (names : ∀ name ∈ Scan.scanReadonly, name ∈ readonly) : Effect LaserFragment.fn_934 c t (fun _ => False) :=
   effect_of_read live path.frame path.callers
     (ScanProgress.Decimal.restrict_read read (fun name member => names name (Scan.scan_readonly ▸ member)))

 theorem actual (live : LiveFrame inlineScan c) (path : ScanProgress.Path inlineProgram a c t)
    (read : CoreRules.ReadEffect readonly c.frame c.state t.state)
    (names : ∀ name ∈ Scan.scanReadonly, name ∈ readonly) : Effect inlineScan c t (fun _ => False) :=
   effect_of_read live path.frame path.callers
     (ScanProgress.Decimal.restrict_read read (by intro name member; apply names name; rwa [←Scan.scan_readonly,←ScanProgress.params_eq,←scan_params]))

 theorem coordinates (carry : Inputs c (ScanJoint.Identifier.carry byte begin finish (begin-base+1)))
    (frame : t.frame = c.frame) (read : CoreRules.ReadEffect ScanJoint.Quoted.Color.keep c.frame c.state t.state)
    (cursor : t.frame.read t.state "i@1393" = .ok (u64 next)) :
    Inputs t (ScanJoint.Quoted.Color.coordinates begin next finish base) := by
   have held := ScanJoint.Quoted.Color.held_after carry frame read
   intro nv member
   simp only [ScanJoint.Quoted.Color.coordinates,List.mem_cons,List.not_mem_nil,or_false] at member
   rcases member with rfl | rfl | rfl | rfl
   · exact cursor
   all_goals exact held _ (by simp [ScanJoint.Identifier.carry])

#print axioms actual
end SInline.ScanReadEffects
