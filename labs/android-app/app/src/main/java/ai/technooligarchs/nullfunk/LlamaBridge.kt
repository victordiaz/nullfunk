package ai.technooligarchs.nullfunk

object LlamaBridge {
    init {
        System.loadLibrary("llama_android")
    }

    external fun nativeLoadModel(path: String): Boolean
    external fun nativeGenerate(systemPrompt: String, userPrompt: String, maxTokens: Int): String
    external fun nativeUnload()
}
