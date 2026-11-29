#include <jni.h>
#include <android/log.h>
#include <llama.h>
#include <mutex>
#include <string>
#include <vector>
#include <thread>
#include <algorithm>
#include <chrono>
#include <cstdint>

#define LOGI(...) __android_log_print(ANDROID_LOG_INFO, "NullfunkLlama", __VA_ARGS__)
#define LOGE(...) __android_log_print(ANDROID_LOG_ERROR, "NullfunkLlama", __VA_ARGS__)

static constexpr int32_t kContextSize = 2048;

static std::mutex g_mtx;
static llama_model * g_model = nullptr;
static llama_context * g_ctx = nullptr;
static bool g_backend_inited = false;

static void free_locked() {
    if (g_ctx) {
        llama_free(g_ctx);
        g_ctx = nullptr;
    }
    if (g_model) {
        llama_model_free(g_model);
        g_model = nullptr;
    }
}

// JNI NewStringUTF requires valid Modified UTF-8 (1-3 byte BMP sequences, no embedded NUL).
// Strip invalid/incomplete UTF-8 bytes or 4-byte supplementary codepoints to avoid CheckJNI aborts.
static std::string sanitize_for_jni_utf8(const std::string & in) {
    std::string clean;
    clean.reserve(in.size());
    size_t i = 0;
    const size_t n = in.size();
    while (i < n) {
        unsigned char c = static_cast<unsigned char>(in[i]);
        if (c == 0) {
            i++;
            continue;
        }
        if (c < 0x80) {
            clean.push_back(static_cast<char>(c));
            i++;
        } else if ((c & 0xE0) == 0xC0 && i + 1 < n) {
            unsigned char c1 = static_cast<unsigned char>(in[i + 1]);
            if ((c1 & 0xC0) == 0x80 && c >= 0xC2) {
                clean.push_back(static_cast<char>(c));
                clean.push_back(static_cast<char>(c1));
                i += 2;
            } else {
                i++;
            }
        } else if ((c & 0xF0) == 0xE0 && i + 2 < n) {
            unsigned char c1 = static_cast<unsigned char>(in[i + 1]);
            unsigned char c2 = static_cast<unsigned char>(in[i + 2]);
            if ((c1 & 0xC0) == 0x80 && (c2 & 0xC0) == 0x80) {
                uint32_t cp = ((c & 0x0F) << 12) | ((c1 & 0x3F) << 6) | (c2 & 0x3F);
                if (cp >= 0x800 && !(cp >= 0xD800 && cp <= 0xDFFF)) {
                    clean.push_back(static_cast<char>(c));
                    clean.push_back(static_cast<char>(c1));
                    clean.push_back(static_cast<char>(c2));
                }
                i += 3;
            } else {
                i++;
            }
        } else if ((c & 0xF8) == 0xF0 && i + 3 < n) {
            // Skip 4-byte UTF-8 (supplementary plane / emoji) which NewStringUTF rejects
            i += 4;
        } else {
            i++;
        }
    }
    return clean;
}

extern "C" JNIEXPORT jboolean JNICALL
Java_ai_technooligarchs_nullfunk_LlamaBridge_nativeLoadModel(
        JNIEnv * env, jclass, jstring jpath) {
    std::lock_guard<std::mutex> lock(g_mtx);
    const char * cpath = env->GetStringUTFChars(jpath, nullptr);
    std::string path(cpath ? cpath : "");
    env->ReleaseStringUTFChars(jpath, cpath);

    if (!g_backend_inited) {
        llama_backend_init();
        g_backend_inited = true;
    }
    free_locked();

    llama_model_params mparams = llama_model_default_params();
    mparams.n_gpu_layers = 0;
    g_model = llama_model_load_from_file(path.c_str(), mparams);
    if (!g_model) {
        LOGE("Failed to load model: %s", path.c_str());
        return JNI_FALSE;
    }

    int n_threads = 4; // Tensor G4 has 1x X4 + 3x A720 performance cores
    llama_context_params cparams = llama_context_default_params();
    cparams.n_ctx = kContextSize;
    cparams.n_batch = 512;
    cparams.n_threads = n_threads;
    cparams.n_threads_batch = n_threads;

    g_ctx = llama_init_from_model(g_model, cparams);
    if (!g_ctx) {
        LOGE("Failed to create llama context");
        free_locked();
        return JNI_FALSE;
    }
    LOGI("Loaded model %s with %d threads (n_ctx=%d)", path.c_str(), n_threads, kContextSize);
    return JNI_TRUE;
}

extern "C" JNIEXPORT void JNICALL
Java_ai_technooligarchs_nullfunk_LlamaBridge_nativeUnload(JNIEnv *, jclass) {
    std::lock_guard<std::mutex> lock(g_mtx);
    free_locked();
}

extern "C" JNIEXPORT jstring JNICALL
Java_ai_technooligarchs_nullfunk_LlamaBridge_nativeGenerate(
        JNIEnv * env, jclass, jstring jsys, jstring juser, jint max_tokens) {
    std::lock_guard<std::mutex> lock(g_mtx);
    if (!g_model || !g_ctx) {
        return env->NewStringUTF("{\"error\":\"model not loaded\"}");
    }

    const char * csys = env->GetStringUTFChars(jsys, nullptr);
    const char * cusr = env->GetStringUTFChars(juser, nullptr);
    std::string sys_str(csys ? csys : "");
    std::string usr_str(cusr ? cusr : "");
    env->ReleaseStringUTFChars(jsys, csys);
    env->ReleaseStringUTFChars(juser, cusr);

    // Qwen3 / Qwen3.5 ChatML format with thinking disabled (<think>\n\n</think>\n\n)
    std::string prompt =
            "<|im_start|>system\n" + sys_str + "<|im_end|>\n"
            "<|im_start|>user\n" + usr_str + "<|im_end|>\n"
            "<|im_start|>assistant\n<think>\n\n</think>\n\n";

    const llama_vocab * vocab = llama_model_get_vocab(g_model);
    std::vector<llama_token> tokens(prompt.size() + 32);
    int32_t n_tok = llama_tokenize(
            vocab, prompt.c_str(), (int32_t) prompt.size(),
            tokens.data(), (int32_t) tokens.size(), true, true);
    if (n_tok < 0) {
        tokens.resize((size_t) (-n_tok));
        n_tok = llama_tokenize(
                vocab, prompt.c_str(), (int32_t) prompt.size(),
                tokens.data(), (int32_t) tokens.size(), true, true);
    }
    if (n_tok <= 0) {
        return env->NewStringUTF("{\"error\":\"tokenize failed\"}");
    }
    if (n_tok >= kContextSize - 64) {
        LOGE("Prompt too long for context: %d >= %d", n_tok, kContextSize - 64);
        return env->NewStringUTF("{\"error\":\"prompt exceeds context\"}");
    }
    tokens.resize((size_t) n_tok);

    llama_memory_clear(llama_get_memory(g_ctx), true);

    auto t0 = std::chrono::steady_clock::now();
    const int32_t batch_cap = 512;
    for (int32_t off = 0; off < n_tok; off += batch_cap) {
        int32_t chunk = std::min(batch_cap, n_tok - off);
        llama_batch batch = llama_batch_get_one(tokens.data() + off, chunk);
        if (llama_decode(g_ctx, batch) != 0) {
            return env->NewStringUTF("{\"error\":\"prompt decode failed\"}");
        }
    }
    auto t1 = std::chrono::steady_clock::now();
    LOGI("Prompt decoded (%d tok) in %lld ms", n_tok,
         (long long) std::chrono::duration_cast<std::chrono::milliseconds>(t1 - t0).count());

    uint32_t seed = static_cast<uint32_t>(
            std::chrono::steady_clock::now().time_since_epoch().count() & 0xFFFFFFFFu);
    auto sparams = llama_sampler_chain_default_params();
    llama_sampler * smpl = llama_sampler_chain_init(sparams);
    llama_sampler_chain_add(smpl, llama_sampler_init_temp(0.35f));
    llama_sampler_chain_add(smpl, llama_sampler_init_dist(seed));

    std::string out;
    out.reserve(512);
    int max_gen = std::min(320, kContextSize - n_tok - 1);
    int limit = std::max(64, std::min(max_gen, (int) max_tokens));
    int brace_depth = 0;
    bool seen_open = false;
    bool in_string = false;
    bool escape = false;

    for (int i = 0; i < limit; ++i) {
        llama_token tok = llama_sampler_sample(smpl, g_ctx, -1);
        if (llama_vocab_is_eog(vocab, tok)) {
            break;
        }
        char buf[128];
        int n = llama_token_to_piece(vocab, tok, buf, sizeof(buf), 0, false);
        if (n > 0) {
            out.append(buf, (size_t) n);
            for (int k = 0; k < n; ++k) {
                char ch = buf[k];
                if (escape) {
                    escape = false;
                    continue;
                }
                if (ch == '\\' && in_string) {
                    escape = true;
                    continue;
                }
                if (ch == '"') {
                    in_string = !in_string;
                    continue;
                }
                if (!in_string) {
                    if (ch == '{') {
                        brace_depth++;
                        seen_open = true;
                    } else if (ch == '}') {
                        brace_depth--;
                    }
                }
            }
            if (seen_open && brace_depth <= 0) {
                break;
            }
        }
        if (i == 0 || (i + 1) % 32 == 0) {
            auto tn = std::chrono::steady_clock::now();
            LOGI("Gen tok %d (%lld ms): %.80s", i + 1,
                 (long long) std::chrono::duration_cast<std::chrono::milliseconds>(tn - t1).count(),
                 out.c_str());
        }
        llama_batch next = llama_batch_get_one(&tok, 1);
        if (llama_decode(g_ctx, next) != 0) {
            break;
        }
    }

    llama_sampler_free(smpl);
    std::string safe_out = sanitize_for_jni_utf8(out);
    LOGI("Generated %zu chars (prompt=%d tok): %.140s", safe_out.size(), n_tok, safe_out.c_str());
    return env->NewStringUTF(safe_out.c_str());
}
