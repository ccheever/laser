    fn fields(body:&BodyWitness)->[&str;3]{[&body.body,&body.plan_code_sha256,&body.emitted_js]}
    let (text,strings,rows,slots)=witness_inputs(plan);
    review(final_artifact_bytes,&witness.artifact_sha256,&witness.build_recipe_sha256,recipe_digest,
        fail_closed_unknown,&witness.unvalidated,witness.bodies.iter().flat_map(fields),
        &text,&strings,&rows,plan.derives.len().try_into().unwrap(),&slots,plan.router.is_some())
}
