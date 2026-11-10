// Real llama.cpp model graph; no benchmark layer graph is constructed here.
#include <llama.h>
#include <ggml.h>
#include <ggml-backend.h>
#include <fstream>
#include <iostream>
#include <string>
#include <vector>

struct Capture { std::string directory, phase; };
static bool callback(ggml_tensor * t, bool ask, void * opaque) {
    std::string name(t->name);
    bool wanted = name.rfind("l_out-", 0) == 0 ||
        (name.rfind("Kcur-", 0) == 0 && t->op == GGML_OP_ROPE) ||
        (name.rfind("Vcur-", 0) == 0);
    if (ask) return wanted;
    if (!wanted) return true;
    auto & c = *static_cast<Capture *>(opaque);
    if (t->type != GGML_TYPE_F32 || !ggml_is_contiguous(t)) std::abort();
    std::vector<float> data(ggml_nelements(t));
    ggml_backend_tensor_get(t, data.data(), 0, data.size()*sizeof(float));
    std::ofstream out(c.directory+"/"+c.phase+"-"+name+".f32", std::ios::binary);
    out.write(reinterpret_cast<char *>(data.data()), data.size()*sizeof(float));
    std::cout << c.phase << " " << name << " " << ggml_op_name(t->op);
    for (auto n : t->ne) std::cout << " " << n;
    std::cout << "\n";
    return bool(out);
}
int main(int argc, char ** argv) {
    if (argc != 4) return 1;
    llama_backend_init();
    auto mp = llama_model_default_params(); mp.n_gpu_layers = 99;
    auto * model = llama_model_load_from_file(argv[1], mp);
    if (!model) return 2;
    std::ifstream input(argv[2]);
    std::string prompt((std::istreambuf_iterator<char>(input)), {});
    const auto * vocab = llama_model_get_vocab(model);
    std::vector<llama_token> tokens(prompt.size()+16);
    int n = llama_tokenize(vocab, prompt.data(), prompt.size(), tokens.data(), tokens.size(), true, false);
    if (n < 1024) return 3;
    tokens.resize(1024);
    std::ofstream ids(std::string(argv[3])+"/token-ids.i32", std::ios::binary);
    ids.write(reinterpret_cast<char *>(tokens.data()), tokens.size()*4); ids.close();
    Capture capture{argv[3], "prefix"};
    auto cp = llama_context_default_params();
    cp.n_ctx = 1024; cp.n_batch = 1024; cp.n_ubatch = 1024;
    cp.flash_attn_type = LLAMA_FLASH_ATTN_TYPE_ENABLED;
    cp.type_k = GGML_TYPE_F16; cp.type_v = GGML_TYPE_F16;
    cp.cb_eval = callback; cp.cb_eval_user_data = &capture;
    auto * ctx = llama_init_from_model(model, cp);
    if (!ctx) return 4;
    if (llama_decode(ctx, llama_batch_get_one(tokens.data(), 1023))) return 5;
    capture.phase = "decode";
    if (llama_decode(ctx, llama_batch_get_one(tokens.data()+1023, 1))) return 6;
    llama_free(ctx); llama_model_free(model); llama_backend_free();
}
