import SInline.EmitCertificates
import SInline.ReadRoots

-- @ref LLP 0002.003#118-s4-the-route — quote each argument expression once and check its original-caller read support.
namespace SInline.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

 def valueArguments (site : Call) : List Expr := site.arguments.filterMap fun arg =>
    match arg with | .value e => some e | _ => none
 def valueArgument (site : Call) (index : Nat) : Expr := (valueArguments site).getD index (.lit (.bool false))

 theorem valueArgument_member (site : Call) (index : Nat) (bound : index < (valueArguments site).length) :
    valueArgument site index ∈ valueArguments site := by
  unfold valueArgument
  rw [List.getD_eq_getElem?_getD,List.getElem?_eq_getElem bound]
  exact List.getElem_mem bound

 structure EmitArguments (site : Call) (cert : EmitCertificate site) : Prop where
  pattern : site.arguments = [.buffer "toks",.value (valueArgument site 0),.value (valueArgument site 1),
    .value (valueArgument site 2),.value (valueArgument site 3),.inout (LexState.names (callerStateName site))]
  snapshots : cert.expansion.snapshots = [(cert.expansion.name "kind@937",valueArgument site 0),
    (cert.expansion.name "begin@948",valueArgument site 1),(cert.expansion.name "end@961",valueArgument site 2),
    (cert.expansion.name "col@972",valueArgument site 3)]
  scalar : ∀ e ∈ valueArguments site, ReadRoots.scalarOnly e = true
  declared : ∀ e ∈ valueArguments site, ∀ n ∈ ReadSupport.used e,
    n ∈ (sourceFunction site).locals.map (·.name)
  membership : ∀ i, i < 4 → valueArgument site i ∈ valueArguments site

 theorem emit00_arguments : EmitArguments emit00 emit00Certificate where
  pattern := rfl
  snapshots := rfl
  scalar := by decide +kernel
  declared := by decide +kernel
  membership := by
    intro i bound
    exact valueArgument_member _ _ bound

 theorem emit01_arguments : EmitArguments emit01 emit01Certificate where
  pattern := rfl
  snapshots := rfl
  scalar := by decide +kernel
  declared := by decide +kernel
  membership := by
    intro i bound
    exact valueArgument_member _ _ bound

 theorem emit02_arguments : EmitArguments emit02 emit02Certificate where
  pattern := rfl
  snapshots := rfl
  scalar := by decide +kernel
  declared := by decide +kernel
  membership := by
    intro i bound
    exact valueArgument_member _ _ bound

 theorem emit03_arguments : EmitArguments emit03 emit03Certificate where
  pattern := rfl
  snapshots := rfl
  scalar := by decide +kernel
  declared := by decide +kernel
  membership := by
    intro i bound
    exact valueArgument_member _ _ bound

 theorem emit04_arguments : EmitArguments emit04 emit04Certificate where
  pattern := rfl
  snapshots := rfl
  scalar := by decide +kernel
  declared := by decide +kernel
  membership := by
    intro i bound
    exact valueArgument_member _ _ bound

 theorem emit05_arguments : EmitArguments emit05 emit05Certificate where
  pattern := rfl
  snapshots := rfl
  scalar := by decide +kernel
  declared := by decide +kernel
  membership := by
    intro i bound
    exact valueArgument_member _ _ bound

 theorem emit06_arguments : EmitArguments emit06 emit06Certificate where
  pattern := rfl
  snapshots := rfl
  scalar := by decide +kernel
  declared := by decide +kernel
  membership := by
    intro i bound
    exact valueArgument_member _ _ bound

#print axioms emit00_arguments
#print axioms emit06_arguments
end SInline.Sites
