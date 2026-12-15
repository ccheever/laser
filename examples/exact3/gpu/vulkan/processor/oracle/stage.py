def stage(crate):
    tests=crate/"tests"
    p=tests/"support/processor.rs"
    stock=p.read_text().replace("fn spread(","fn stock_spread(").replace("fn mean_khz(","fn stock_mean_khz(")
    p.write_text(stock+Path("oracle/numeric.in").read_text())
    return '''#[path="../../measurements/admission.rs"] mod judge;
#[path="support/processor.rs"] mod processor;
#[path="support/processor_tests.rs"] mod processor_tests;
'''
