import S4Homes.Statements
import Validator.Lower.FragmentV1Alloc.Compiler
import Validator.Lower.FragmentV1.Certificate

/-!
[inferred] A parallel generic compiler configuration protects the exact S3
source/receipt pins. Allocation, resolution, checked encoding and placement
are shared; only home width and undefined-local initialization vary.
-- @ref LLP 0002.003#118-s4-the-route — reusable home representation layer.
-/
namespace Validator.Lower.FragmentV1.S4Homes
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc

def emitImageRaw (options : LoweringOptions) (p : Program)
    (candidate : AllocationCandidate) : LowerM Image := do
  if !(decide (EntryShape p)) then throw (.unsupported "entry ABI shape")
  if p.functions.any (fun fn => fn.locals.any (fun decl => decl.ty == .lane128)) then
    throw (.unsupported "lane128 local")
  -- S3's certificate rejected escaping loop preparations; the configured
  -- compiler has no certificate, so it refuses them here (R3 jump rows).
  if !(p.functions.all (fun fn => Certificate.loopPreparationsSupported fn.body)) then
    throw (.unsupported "escaping loop preparation")
  layoutSymbolic p candidate (← configuredProgram options p candidate)

def emitImage (options : LoweringOptions) (p : Program)
    (candidate : AllocationCandidate) : LowerM Image := do
  Encode.checkedImage p (← emitImageRaw options p candidate)

def compiler (options : LoweringOptions) : Compiler :=
  Encode.compiler check (fun p => .ok (plan p)) (emitImage options)

theorem checkerSound (options : LoweringOptions) : CheckerSound (compiler options) := check_sound

theorem encodeRoundTrip (options : LoweringOptions) : EncodeRoundTrip (compiler options) :=
  Encode.EncodeRoundTrip (compiler options) rfl

theorem placementSound (options : LoweringOptions) : PlacementSound (compiler options) :=
  Encode.PlacementSound check (fun p => .ok (plan p)) (emitImage options)

#print axioms checkerSound
#print axioms encodeRoundTrip
#print axioms placementSound
end Validator.Lower.FragmentV1.S4Homes
