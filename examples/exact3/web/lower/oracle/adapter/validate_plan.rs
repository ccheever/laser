    let actual=sha256_hex(final_artifact_bytes);
    verify_header(&witness.artifact_sha256,&actual,&witness.build_recipe_sha256,recipe_digest,fail_closed_unknown,&witness.unvalidated)?;
    let expected=build_witness_with_digest(plan,actual,recipe_digest);
    fn fields(body:&BodyWitness)->[&str;3]{[&body.body,&body.plan_code_sha256,&body.emitted_js]}
    verify_bodies(witness.bodies.iter().flat_map(fields),expected.bodies.iter().flat_map(fields))
}
