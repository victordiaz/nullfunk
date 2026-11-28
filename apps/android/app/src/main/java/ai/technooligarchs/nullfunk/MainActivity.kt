package ai.technooligarchs.nullfunk

import android.annotation.SuppressLint
import android.graphics.Color
import android.net.Uri
import android.os.Bundle
import android.util.Log
import android.view.View
import android.view.ViewGroup
import android.webkit.JavascriptInterface
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.activity.result.contract.ActivityResultContracts
import androidx.appcompat.app.AppCompatActivity
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import androidx.webkit.WebViewAssetLoader
import org.json.JSONObject
import java.io.File
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicBoolean

class MainActivity : AppCompatActivity() {

    companion object {
        private const val TAG = "NullfunkMain"
        private const val FACEPLATE_URL =
            "https://appassets.androidplatform.net/assets/screen/index.html"
        private const val PRIMARY_MODEL_FILENAME = "nullfunk-dj-v1-0.8b.gguf"
        private val AUTO_LOAD_MODEL_FILENAMES = listOf(
            "nullfunk-dj-v1-0.8b.gguf",
            "nullfunk-dj-q4km.gguf",
            "nullfunk-dj-v1-0.8b-q4.gguf"
        )
    }

    private val worker = Executors.newSingleThreadExecutor()
    private val playing = AtomicBoolean(false)
    private val recording = AtomicBoolean(false)
    private val modelLoaded = AtomicBoolean(false)
    private val modelBusy = AtomicBoolean(false)

    @Volatile
    private var modelStatusLabel: String = "OFFLINE FALLBACK"

    @Volatile
    private var loadedModelName: String = "offline-director"

    @Volatile
    private var latestWorldJson: String = ""

    private lateinit var webView: WebView

    private val pickModelLauncher = registerForActivityResult(
        ActivityResultContracts.OpenDocument()
    ) { uri: Uri? ->
        if (uri != null) importAndLoadModel(uri)
    }

    @SuppressLint("SetJavaScriptEnabled")
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        WindowCompat.setDecorFitsSystemWindows(window, false)
        WindowInsetsControllerCompat(window, window.decorView).apply {
            hide(WindowInsetsCompat.Type.statusBars())
            systemBarsBehavior = WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
        }

        AudioBridge.ensureStarted(applicationContext)

        val assetLoader = WebViewAssetLoader.Builder()
            .addPathHandler("/assets/", WebViewAssetLoader.AssetsPathHandler(this))
            .build()

        webView = WebView(this).apply {
            layoutParams = ViewGroup.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT
            )
            setBackgroundColor(Color.parseColor("#0C0D10"))
            setLayerType(View.LAYER_TYPE_HARDWARE, null)
            overScrollMode = View.OVER_SCROLL_NEVER

            settings.apply {
                javaScriptEnabled = true
                domStorageEnabled = true
                allowFileAccess = false
                allowContentAccess = false
                mediaPlaybackRequiresUserGesture = false
                cacheMode = WebSettings.LOAD_NO_CACHE
            }

            webViewClient = object : WebViewClient() {
                override fun shouldInterceptRequest(
                    view: WebView,
                    request: WebResourceRequest
                ): WebResourceResponse? {
                    return assetLoader.shouldInterceptRequest(request.url)
                }

                override fun onPageFinished(view: WebView, url: String?) {
                    super.onPageFinished(view, url)
                    // Make the top-right model status pill open the Android .gguf document picker
                    view.evaluateJavascript(
                        """
                        (function() {
                          var pill = document.getElementById('nf-model-status');
                          if (pill && !pill.dataset.pickerBound) {
                            pill.dataset.pickerBound = '1';
                            pill.style.cursor = 'pointer';
                            pill.title = 'Tap to load local .gguf model';
                            pill.addEventListener('click', function() {
                              if (window.NullfunkAndroid && window.NullfunkAndroid.pickModel) {
                                window.NullfunkAndroid.pickModel();
                              }
                            });
                          }
                        })();
                        """.trimIndent(),
                        null
                    )
                }
            }

            addJavascriptInterface(NullfunkJsBridge(), "NullfunkAndroid")
            loadUrl(FACEPLATE_URL)
        }

        setContentView(webView)
        tryAutoLoadModel()
    }

    override fun onDestroy() {
        super.onDestroy()
        if (isFinishing) {
            webView.removeJavascriptInterface("NullfunkAndroid")
            webView.destroy()
            AudioBridge.shutdown()
            if (LlamaBridge.isNativeAvailable) {
                worker.execute { LlamaBridge.nativeUnload() }
            }
            worker.shutdown()
        }
    }

    private fun tryAutoLoadModel() {
        val extDir = getExternalFilesDir(null)
        val candidates = buildList {
            for (name in AUTO_LOAD_MODEL_FILENAMES) {
                if (extDir != null) add(File(extDir, name))
                add(File(filesDir, name))
                add(File("/sdcard/Download/$name"))
            }
        }
        val found = candidates.firstOrNull { it.exists() && it.canRead() && it.length() > 10_000_000L }
        if (found != null) {
            loadModelFromPath(found.absolutePath, found.name)
        }
    }

    private fun importAndLoadModel(uri: Uri) {
        modelBusy.set(true)
        modelStatusLabel = "COPYING..."
        worker.execute {
            try {
                val dest = File(getExternalFilesDir(null) ?: filesDir, PRIMARY_MODEL_FILENAME)
                contentResolver.openInputStream(uri)?.use { input ->
                    dest.outputStream().use { output -> input.copyTo(output, 1024 * 1024) }
                }
                loadModelFromPath(dest.absolutePath, dest.name)
            } catch (e: Exception) {
                Log.e(TAG, "Model import failed", e)
                modelBusy.set(false)
                modelLoaded.set(false)
                modelStatusLabel = "OFFLINE FALLBACK"
            }
        }
    }

    private fun loadModelFromPath(path: String, displayName: String) {
        if (!LlamaBridge.isNativeAvailable) {
            modelLoaded.set(false)
            modelStatusLabel = "OFFLINE FALLBACK"
            return
        }
        modelBusy.set(true)
        modelStatusLabel = "LOADING 0.8B..."
        worker.execute {
            val t0 = System.currentTimeMillis()
            val ok = LlamaBridge.nativeLoadModel(path)
            val dt = System.currentTimeMillis() - t0
            modelBusy.set(false)
            modelLoaded.set(ok)
            if (ok) {
                loadedModelName = displayName
                modelStatusLabel = "0.8B READY"
                Log.i(TAG, "Loaded $displayName in ${dt}ms")
            } else {
                loadedModelName = "offline-director"
                modelStatusLabel = "OFFLINE FALLBACK"
                Log.w(TAG, "Failed to load GGUF at $path")
            }
        }
    }

    private fun normalizeMacroName(name: String): String = when (name.trim().lowercase()) {
        "static" -> "radio_static"
        "tape" -> "tape_wear"
        else -> name.trim().lowercase()
    }

    private fun extractFirstJsonObject(raw: String): String? {
        val start = raw.indexOf('{')
        if (start < 0) return null
        var depth = 0
        var inString = false
        var escape = false
        for (i in start until raw.length) {
            val ch = raw[i]
            if (escape) {
                escape = false
                continue
            }
            if (ch == '\\' && inString) {
                escape = true
                continue
            }
            if (ch == '"') {
                inString = !inString
                continue
            }
            if (!inString) {
                if (ch == '{') depth++
                else if (ch == '}') {
                    depth--
                    if (depth == 0) {
                        return raw.substring(start, i + 1)
                    }
                }
            }
        }
        return null
    }

    private fun runOfflineFallback(prompt: String): String {
        val out = AudioBridge.nativeDirectOffline(prompt)
        try {
            val obj = JSONObject(out)
            obj.optJSONObject("world")?.let { latestWorldJson = it.toString() }
        } catch (_: Exception) {
            // Keep previous world state if parse fails
        }
        return out
    }

    private fun runDirectorPrompt(prompt: String) {
        val cleaned = prompt.trim()
        if (cleaned.isEmpty()) return

        worker.execute {
            if (!playing.get()) {
                playing.set(true)
                AudioBridge.nativeSetPlaying(true)
            }

            if (modelLoaded.get() && !modelBusy.get()) {
                try {
                    val promptEnvelope = JSONObject(AudioBridge.nativeBuildPrompt(cleaned))
                    val systemPrompt = promptEnvelope.optString("system", "")
                    val userPrompt = promptEnvelope.optString("user", cleaned)
                    if (systemPrompt.isNotEmpty()) {
                        val t0 = System.currentTimeMillis()
                        val raw = LlamaBridge.nativeGenerate(systemPrompt, userPrompt, 320)
                        val genMs = System.currentTimeMillis() - t0
                        val extracted = extractFirstJsonObject(raw)
                        if (extracted != null) {
                            val applied = AudioBridge.nativeApplyDirective(extracted)
                            if (!applied.contains("\"error\"")) {
                                Log.i(TAG, "Applied on-device SLM directive in ${genMs}ms")
                                return@execute
                            }
                            Log.w(TAG, "SLM directive rejected ($applied); falling back offline")
                        } else {
                            Log.w(TAG, "SLM output had no JSON object; falling back offline")
                        }
                    }
                } catch (e: Exception) {
                    Log.w(TAG, "On-device SLM error; falling back offline", e)
                }
            }

            runOfflineFallback(cleaned)
        }
    }

    private inner class NullfunkJsBridge {

        // ── packages/screen/src/faceplate.ts contract ───────────────────────

        @JavascriptInterface
        fun nativeGetSnapshot(): String = AudioBridge.nativeGetSnapshot()

        @JavascriptInterface
        fun getSnapshot(): String = AudioBridge.nativeGetSnapshot()

        @JavascriptInterface
        fun nativeGetWorldState(): String = latestWorldJson

        @JavascriptInterface
        fun getModelStatus(): String = modelStatusLabel

        @JavascriptInterface
        fun setPlaying(isPlaying: Boolean) {
            playing.set(isPlaying)
            AudioBridge.nativeSetPlaying(isPlaying)
        }

        @JavascriptInterface
        fun setRecording(isRecording: Boolean) {
            recording.set(isRecording)
        }

        @JavascriptInterface
        fun setMacro(name: String, value: Float) {
            AudioBridge.nativeSetMacro(normalizeMacroName(name), value)
        }

        @JavascriptInterface
        fun setGenre(genre: String): String = AudioBridge.nativeSetGenre(genre)

        @JavascriptInterface
        fun tuneFrequency(mhz: Float): String = AudioBridge.nativeTune(mhz)

        @JavascriptInterface
        fun tune(freq: Float): String = AudioBridge.nativeTune(freq)

        @JavascriptInterface
        fun directPrompt(prompt: String) {
            runDirectorPrompt(prompt)
        }

        @JavascriptInterface
        fun pickModel() {
            runOnUiThread {
                pickModelLauncher.launch(arrayOf("*/*"))
            }
        }

        // ── packages/inference/src/providers/androidNative.ts contract ──────

        @JavascriptInterface
        fun isReady(): Boolean = modelLoaded.get() && !modelBusy.get()

        @JavascriptInterface
        fun getModelName(): String = loadedModelName

        @JavascriptInterface
        fun generateDirective(reqJson: String): String {
            var prompt = reqJson
            var systemPrompt = ""
            var userPrompt = ""
            try {
                val obj = JSONObject(reqJson)
                prompt = obj.optString("prompt", prompt)
                systemPrompt = obj.optString("systemPrompt", "")
                userPrompt = obj.optString("userPrompt", "")
            } catch (_: Exception) {
                // Treat raw string as listener prompt
            }

            if (modelLoaded.get() && !modelBusy.get()) {
                val sys: String
                val usr: String
                if (systemPrompt.isNotEmpty() && userPrompt.isNotEmpty()) {
                    sys = systemPrompt
                    usr = userPrompt
                } else {
                    val env = JSONObject(AudioBridge.nativeBuildPrompt(prompt))
                    sys = env.optString("system", "")
                    usr = env.optString("user", prompt)
                }
                val raw = LlamaBridge.nativeGenerate(sys, usr, 320)
                val extracted = extractFirstJsonObject(raw)
                if (extracted != null) return extracted
            }

            val offline = runOfflineFallback(prompt)
            return try {
                JSONObject(offline).optJSONObject("directive")?.toString() ?: offline
            } catch (_: Exception) {
                offline
            }
        }
    }
}
