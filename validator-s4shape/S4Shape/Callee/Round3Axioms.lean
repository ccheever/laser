import S4Shape.Callee.Round2Axioms

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit the closed source rows and all eight unchanged-body InternalReplay instances.
namespace S4Shape.Callee.Round3Audit
open Lean Elab Command
set_option maxRecDepth 100000
set_option maxHeartbeats 0
set_option Elab.async false

run_cmd do
  let standard := #[``propext,``Classical.choice,``Quot.sound]
  let env ← getEnv
  let mut checked : Nat := 0
  for (name,info) in env.constants.toList do
    if (`S4Shape.Callee).isPrefixOf name || name.toString.startsWith "_private.S4Shape.Callee." then
      match info with
      | .axiomInfo _ => throwError "new callee axiom: {name}"
      | .thmInfo _ =>
        let axioms ← collectAxioms name
        unless axioms.all standard.contains do
          throwError "{name}: nonstandard axioms/admissions {axioms.toList}"
        checked := checked+1
      | _ => pure ()
  logInfo m!"Callee round 3 audit: {checked} theorem cones checked; zero admissions; all eight InternalReplay instances are closed."

#print axioms boundedOrdinarySource_of_syntax
#print axioms localPrefixBound_of_oldActivation
#print axioms root_frozen
#print axioms Round3.vendor_refines_v2_of_callSites

open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

example : ∀ i : Invocation Lite.program LaserFragment.fn_951 LaserFragment.fn_951 PunctPre,
    InternalReplay lexerS3 Lite.program i.av (Sync (fun _ _ _ => False) [] i) (LocalStop i) :=
  Round2.punct_internal

#print axioms Round2.punct_internal
#print axioms Round3.punct_bounded_source
#print axioms Round3.punct_bound

example : ∀ i : Invocation Lite.program LaserFragment.fn_938 LaserFragment.fn_938 NumberPre,
    InternalReplay lexerS3 Lite.program i.av (Sync (fun _ _ _ => False) [] i) (LocalStop i) :=
  Round2.number_internal

#print axioms Round2.number_internal
#print axioms Round3.number_bounded_source
#print axioms Round3.number_bound

example : ∀ i : Invocation Lite.program LaserFragment.fn_947 LaserFragment.fn_947 TemplatePre,
    InternalReplay lexerS3 Lite.program i.av (Sync templateWrites [] i) (LocalStop i) :=
  Round2.template_internal

#print axioms Round2.template_internal
#print axioms Round3.template_bounded_source
#print axioms Round3.template_bound

example : ∀ i : Invocation Lite.program LaserFragment.fn_950 LaserFragment.fn_950 TrimmedPre,
    InternalReplay lexerS3 Lite.program i.av (Sync (fun _ _ _ => False) [] i) (LocalStop i) :=
  Round2.trimmed_internal

#print axioms Round2.trimmed_internal
#print axioms Round3.trimmed_bounded_source
#print axioms Round3.trimmed_bound

example : ∀ i : Invocation Lite.program LaserFragment.fn_948 LaserFragment.fn_948 DeclarationPre,
    InternalReplay lexerS3 Lite.program i.av (Sync (fun _ _ _ => False) [] i) (LocalStop i) :=
  Round2.declaration_internal

#print axioms Round2.declaration_internal
#print axioms Round3.declaration_bounded_source
#print axioms Round3.declaration_bound

example : ∀ i : Invocation Lite.program LaserFragment.fn_949 LaserFragment.fn_949 VendorPre,
    InternalReplay lexerS3 Lite.program i.av (Sync (fun _ _ _ => False) [] i) (LocalStop i) :=
  Round2.vendor_internal

#print axioms Round2.vendor_internal
#print axioms Round3.vendor_bounded_source
#print axioms Round3.vendor_bound

example : ∀ i : Invocation Lite.program LaserFragment.fn_934 LaserFragment.fn_934 ScanPre,
    InternalReplay lexerS3 Lite.program i.av (Sync scanWritesFor scanMutable i) (LocalStop i) :=
  Round2.scan_internal

#print axioms Round2.scan_internal
#print axioms Round3.scan_bounded_source
#print axioms Round3.scan_bound

example : ∀ i : Invocation Lite.program LaserFragment.fn_935 LaserFragment.fn_935 RootPre,
    InternalReplay lexerS3 Lite.program i.av (Sync (fun a _ => rootWrites a) [] i) (LocalStop i) :=
  Round2.root_internal

#print axioms Round2.root_internal
#print axioms Round3.root_bounded_source
#print axioms Round3.root_bound

end S4Shape.Callee.Round3Audit
