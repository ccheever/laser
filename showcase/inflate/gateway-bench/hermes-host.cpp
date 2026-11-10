// The existing product-pinned Hermes runtime, with only print and a monotonic timer added.
#include <hermes/hermes.h>
#include <jsi/jsi.h>
#include <fstream>
#include <sstream>
#include <iostream>
#include <chrono>
#include <time.h>
using namespace facebook;
int main(int argc, char **argv) {
    if (argc != 2) return 2;
    try {
        auto runtime = facebook::hermes::makeHermesRuntime();
        auto &rt = *runtime;
        rt.global().setProperty(rt, "print", jsi::Function::createFromHostFunction(rt,
            jsi::PropNameID::forAscii(rt, "print"), 1,
            [](jsi::Runtime &r, const jsi::Value &, const jsi::Value *args, size_t n) -> jsi::Value {
                if (n) std::cout << args[0].asString(r).utf8(r) << std::endl;
                return jsi::Value::undefined();
            }));
        auto epoch = clock_gettime_nsec_np(CLOCK_UPTIME_RAW);
        rt.global().setProperty(rt, "benchNow", jsi::Function::createFromHostFunction(rt,
            jsi::PropNameID::forAscii(rt, "benchNow"), 0,
            [epoch](jsi::Runtime &, const jsi::Value &, const jsi::Value *, size_t) -> jsi::Value {
                return double(clock_gettime_nsec_np(CLOCK_UPTIME_RAW) - epoch);
            }));
        std::ifstream f(argv[1], std::ios::binary); std::stringstream data; data << f.rdbuf();
        rt.evaluateJavaScript(std::make_shared<jsi::StringBuffer>(data.str()), argv[1]);
    } catch (const std::exception &e) { std::cerr << e.what() << std::endl; return 1; }
}
