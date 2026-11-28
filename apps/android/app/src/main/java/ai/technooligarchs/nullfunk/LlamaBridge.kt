package ai.technooligarchs.nullfunk

object LlamaBridge {
    @Volatile
    var isNativeAvailable: Boolean = false
        private set

    init {
        isNativeAvailable = try {
            System.loadLibrary("llama_android")
            true
        } catch (_: UnsatisfiedLinkError) {
            false
        }
    }

    external fun nativeLoadModel(path: String): Boolean
    external fun nativeGenerate(systemPrompt: String, userPrompt: String, maxTokens: Int): String
    external fun nativeUnload()
}
