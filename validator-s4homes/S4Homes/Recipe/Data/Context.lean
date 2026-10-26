import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.Allocation
import Validator.Lower.FragmentV1.Simulation.Expressions.LengthInputs

/-!
[observed] Syntax port of `S4Homes/R3/Data/Context.lean` to the atomic recipe builder.

[observed] Context metadata is shared with S3; only the recipe options are new.
-- @ref LLP 0002.003#118-s4-the-route — reuse S3 lookup proofs without its recipe certificate.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1

def toS3Context (ctx : S4Homes.Context) : Certificate.Context :=
  ⟨ctx.program, ctx.allocation, ctx.fn, ctx.frame, ctx.types, ctx.locations⟩

theorem context_to_s3 {p : Program} {image : Image} {ir : Config} {ctx : S4Homes.Context}
    (context : Recipe.ContextAt atomicWide p image ir ctx) :
    Simulation.ContextAt p image ir (toS3Context ctx) := context.2

theorem contextHome_member (p : Program) (image : Image) (ir : Config)
    (ctx : S4Homes.Context) (context : Recipe.ContextAt atomicWide p image ir ctx) (name : Name) (home : Home)
    (selected : S4Homes.contextHome ctx name = .ok home) : home ∈ ctx.frame.homes ∧ home.name = name :=
  Simulation.Expressions.contextHome_member p image ir (toS3Context ctx) (context_to_s3 context) name home selected
theorem context_buffer_names (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static atomicWide p candidate image) (ir : Config) (ctx : S4Homes.Context) (hc : ContextAt atomicWide p image ir ctx) :
    (ctx.frame.descriptors.map (·.name) ++ p.constants.map (·.name)).Nodup := by
  have ha := (h.allocation.2.2.1 ctx.frame hc.2.2.2.2.2.1).2.2.2.2.2.2.2.1
    ctx.fn (Simulation.Expressions.context_function_member p image ir (toS3Context ctx) (context_to_s3 hc))
    (hc.2.2.2.2.1.trans hc.2.2.2.2.2.2.1.symm)
  have hnames := Simulation.Expressions.validated_buffer_names p ctx.fn ctx.types h.valid
    (Simulation.Expressions.context_function_member p image ir (toS3Context ctx) (context_to_s3 hc)) hc.2.2.2.2.2.2.2.1
  rw [Simulation.Expressions.static_buffer_names p ctx.fn ctx.types hc.2.2.2.2.2.2.2.1] at hnames
  rw [ha.2.1]
  exact hnames


end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
