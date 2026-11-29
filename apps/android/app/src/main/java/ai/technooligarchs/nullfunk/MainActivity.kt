package ai.technooligarchs.nullfunk

import android.annotation.SuppressLint
import android.graphics.Color
import android.net.Uri
import android.os.Bundle
import android.provider.OpenableColumns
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
        private const val PRIMARY_MODEL_FILENAME = "nullfunk-dj-v3-qwen3-0.6b-q4.gguf"
        private const val DJ_SYSTEM_PROMPT_V3_COMPACT =
            "You are NULLFUNK NF-01, an offline post-apocalyptic radio-synth DJ. Given State and Request, output ONLY a single minified JSON object (no markdown, no prose):\n" +
                "{\"s\":str<=36 callsign,\"l\":str<=95 evocative in-world radio line (NO DSP/BPM/Hz/filter jargon),\"g\":genre,\"b\":int 55-180,\"k\":key/mode,\"e\":0-1,\"m\":0-1,\"fm\":\"lp\"|\"hp\"|\"bp\"|\"nt\",\"fc\":80-18000,\"fr\":0-0.85,\"rs\":0-1,\"tw\":0-1,\"dm\":0-1,\"rm\":0-1,\"tb\":1-8,\"mr\":[optional muted roles]}\n" +
                "Genres: ambient,dark-ambient,drone,classical,neo-classical,lofi-hiphop,jazz,bossa-nova,soul-funk,reggae-dub,downtempo,afrobeat,berlin-techno,minimal-techno,dub-techno,acid-house,house,deep-house,melodic-techno,synthwave,vaporwave,shoegaze,post-rock,rock,trap,dubstep,drum-and-bass,liquid-dnb.\n" +
                "Roles: drums,bass,chords,pad,arp,lead,dub-stab (omit \"mr\" if none).\n" +
                "Honor exact requested genre, modal key (e.g. D dorian, E phrygian, F lydian), BPM range, and tactical stem mutes (preserve genre on stay/keep edits)."
        private val AUTO_LOAD_MODEL_FILENAMES = listOf(
            "nullfunk-dj-v3-qwen3-0.6b-q4.gguf",
            "nullfunk-dj-v2-qwen3.5-0.8b-q4.gguf",
            "nullfunk-dj-v2-qwen3-0.6b-q4.gguf",
            "nullfunk-dj-v2-lfm2.5-1.2b-q4.gguf",
            "nullfunk-dj.gguf",
            "nullfunk-dj-q4km.gguf",
            "nullfunk-dj-v1-0.8b.gguf",
            "nullfunk-dj-v1-0.8b-q4.gguf"
        )
    }

    private data class ModelActivityState(
        val phase: String,
        val backend: String,
        val modelName: String,
        val detail: String,
        val startedAtMs: Long? = null,
        val lastLatencyMs: Long? = null
    ) {
        fun toJson(): String = JSONObject().apply {
            put("phase", phase)
            put("backend", backend)
            put("modelName", modelName)
            put("detail", detail)
            put("startedAtMs", startedAtMs ?: JSONObject.NULL)
            put("lastLatencyMs", lastLatencyMs ?: JSONObject.NULL)
        }.toString()
    }

    private val worker = Executors.newSingleThreadExecutor()
    private val playing = AtomicBoolean(false)
    private val recording = AtomicBoolean(false)
    private val modelLoaded = AtomicBoolean(false)
    private val modelBusy = AtomicBoolean(false)

    @Volatile
    private var modelStatusLabel: String = "OFFLINE FALLBACK"

    @Volatile
    private var loadedModelName: String = "radio-director"

    @Volatile
    private var modelActivity: ModelActivityState = ModelActivityState(
        phase = "fallback",
        backend = "OFFLINE BRAIN",
        modelName = "radio-director",
        detail = "Offline radio-director active"
    )

    @Volatile
    private var latestWorldJson: String = ""

    private fun activeBackendLabel(name: String = loadedModelName): String = when {
        name.contains("0.6b", ignoreCase = true) -> "ON-DEVICE 0.6B"
        name.contains("1.2b", ignoreCase = true) -> "ON-DEVICE 1.2B"
        else -> "ON-DEVICE 0.8B"
    }

    private fun isCompactV3Model(name: String = loadedModelName): Boolean =
        name.contains("v3", ignoreCase = true)

    @Synchronized
    private fun updateModelActivity(
        phase: String,
        backend: String = if (modelLoaded.get()) activeBackendLabel() else "OFFLINE BRAIN",
        modelName: String = if (modelLoaded.get()) loadedModelName else "radio-director",
        detail: String,
        startedAtMs: Long? = null,
        lastLatencyMs: Long? = modelActivity.lastLatencyMs
    ) {
        modelActivity = ModelActivityState(
            phase = phase,
            backend = backend,
            modelName = modelName,
            detail = detail,
            startedAtMs = startedAtMs,
            lastLatencyMs = lastLatencyMs
        )
    }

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

    private fun resolvePickedFileName(uri: Uri): String {
        val rawName = contentResolver.query(
            uri,
            arrayOf(OpenableColumns.DISPLAY_NAME),
            null,
            null,
            null
        )?.use { cursor ->
            if (cursor.moveToFirst()) {
                val idx = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                if (idx >= 0) cursor.getString(idx) else null
            } else {
                null
            }
        } ?: uri.lastPathSegment
        val cleaned = rawName
            ?.substringAfterLast('/')
            ?.substringAfterLast('\\')
            ?.trim()
            ?.takeIf { it.isNotEmpty() }
            ?: "imported-model.gguf"
        return if (cleaned.endsWith(".gguf", ignoreCase = true)) cleaned else "$cleaned.gguf"
    }

    private fun importAndLoadModel(uri: Uri) {
        val targetName = resolvePickedFileName(uri)
        val backendLabel = activeBackendLabel(targetName)
        modelBusy.set(true)
        modelStatusLabel = "COPYING..."
        updateModelActivity(
            phase = "loading",
            backend = backendLabel,
            modelName = targetName,
            detail = "Copying $targetName...",
            startedAtMs = System.currentTimeMillis()
        )
        worker.execute {
            try {
                val dest = File(getExternalFilesDir(null) ?: filesDir, targetName)
                contentResolver.openInputStream(uri)?.use { input ->
                    dest.outputStream().use { output -> input.copyTo(output, 1024 * 1024) }
                }
                loadModelFromPath(dest.absolutePath, dest.name)
            } catch (e: Exception) {
                Log.e(TAG, "Model import failed", e)
                modelBusy.set(false)
                modelLoaded.set(false)
                loadedModelName = "radio-director"
                modelStatusLabel = "OFFLINE FALLBACK"
                updateModelActivity(
                    phase = "error",
                    backend = "OFFLINE BRAIN",
                    modelName = "radio-director",
                    detail = "Model copy failed — using offline brain",
                    startedAtMs = null
                )
            }
        }
    }

    private fun loadModelFromPath(path: String, displayName: String) {
        if (!LlamaBridge.isNativeAvailable) {
            modelBusy.set(false)
            modelLoaded.set(false)
            loadedModelName = "radio-director"
            modelStatusLabel = "OFFLINE FALLBACK"
            updateModelActivity(
                phase = "fallback",
                backend = "OFFLINE BRAIN",
                modelName = "radio-director",
                detail = "Offline radio-director active",
                startedAtMs = null
            )
            return
        }
        val label = activeBackendLabel(displayName)
        modelBusy.set(true)
        modelStatusLabel = "LOADING..."
        val loadStartedAt = System.currentTimeMillis()
        updateModelActivity(
            phase = "loading",
            backend = label,
            modelName = displayName,
            detail = "Loading $displayName...",
            startedAtMs = loadStartedAt
        )
        worker.execute {
            val t0 = System.currentTimeMillis()
            val ok = LlamaBridge.nativeLoadModel(path)
            val dt = System.currentTimeMillis() - t0
            modelBusy.set(false)
            modelLoaded.set(ok)
            if (ok) {
                loadedModelName = displayName
                modelStatusLabel = "$label READY"
                updateModelActivity(
                    phase = "ready",
                    backend = label,
                    modelName = displayName,
                    detail = "$displayName ready · ${dt}ms load",
                    startedAtMs = null,
                    lastLatencyMs = dt
                )
                Log.i(TAG, "Loaded $displayName in ${dt}ms")
            } else {
                loadedModelName = "radio-director"
                modelStatusLabel = "OFFLINE FALLBACK"
                updateModelActivity(
                    phase = "fallback",
                    backend = "OFFLINE BRAIN",
                    modelName = "radio-director",
                    detail = "Load failed — using offline brain",
                    startedAtMs = null
                )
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
        val preview = cleaned.take(48)

        worker.execute {
            if (!playing.get()) {
                playing.set(true)
                AudioBridge.nativeSetPlaying(true)
            }

            val startedAt = System.currentTimeMillis()

            if (modelLoaded.get() && !modelBusy.get()) {
                val backendLabel = activeBackendLabel()
                val compactV3 = isCompactV3Model()
                modelBusy.set(true)
                modelStatusLabel = "THINKING..."
                updateModelActivity(
                    phase = "thinking",
                    backend = backendLabel,
                    modelName = loadedModelName,
                    detail = "Thinking: \"$preview\"...",
                    startedAtMs = startedAt
                )
                try {
                    val promptEnvelope = JSONObject(AudioBridge.nativeBuildPrompt(cleaned))
                    val systemPrompt = if (compactV3) {
                        DJ_SYSTEM_PROMPT_V3_COMPACT
                    } else {
                        promptEnvelope.optString("system", "")
                    }
                    val userPrompt = promptEnvelope.optString("user", cleaned)
                    if (systemPrompt.isNotEmpty()) {
                        updateModelActivity(
                            phase = "generating",
                            backend = backendLabel,
                            modelName = loadedModelName,
                            detail = "Generating: \"$preview\"...",
                            startedAtMs = startedAt
                        )
                        val maxTokens = if (compactV3) 160 else 320
                        val raw = LlamaBridge.nativeGenerate(systemPrompt, userPrompt, maxTokens)
                        val extracted = extractFirstJsonObject(raw)
                        if (extracted != null) {
                            updateModelActivity(
                                phase = "applying",
                                backend = backendLabel,
                                modelName = loadedModelName,
                                detail = "Applying directive...",
                                startedAtMs = startedAt
                            )
                            val applied = AudioBridge.nativeApplyDirective(extracted)
                            val totalMs = System.currentTimeMillis() - startedAt
                            if (!applied.contains("\"error\"")) {
                                modelStatusLabel = "$backendLabel READY"
                                updateModelActivity(
                                    phase = "ready",
                                    backend = backendLabel,
                                    modelName = loadedModelName,
                                    detail = "$loadedModelName ready",
                                    startedAtMs = null,
                                    lastLatencyMs = totalMs
                                )
                                Log.i(TAG, "Applied on-device SLM directive in ${totalMs}ms")
                                return@execute
                            }
                            Log.w(TAG, "SLM directive rejected ($applied); falling back offline")
                        } else {
                            Log.w(TAG, "SLM output had no JSON object; falling back offline")
                        }
                    }
                } catch (e: Exception) {
                    Log.w(TAG, "On-device SLM error; falling back offline", e)
                } finally {
                    modelBusy.set(false)
                }

                updateModelActivity(
                    phase = "applying",
                    backend = "OFFLINE BRAIN",
                    modelName = "radio-director",
                    detail = "Applying offline fallback...",
                    startedAtMs = startedAt
                )
                runOfflineFallback(cleaned)
                val totalMs = System.currentTimeMillis() - startedAt
                modelStatusLabel = if (modelLoaded.get()) "0.8B READY" else "OFFLINE FALLBACK"
                updateModelActivity(
                    phase = "fallback",
                    backend = "OFFLINE BRAIN",
                    modelName = "radio-director",
                    detail = "Validation failed — offline brain applied",
                    startedAtMs = null,
                    lastLatencyMs = totalMs
                )
                return@execute
            }

            updateModelActivity(
                phase = "thinking",
                backend = "OFFLINE BRAIN",
                modelName = "radio-director",
                detail = "Routing offline: \"$preview\"...",
                startedAtMs = startedAt
            )
            runOfflineFallback(cleaned)
            val totalMs = System.currentTimeMillis() - startedAt
            modelStatusLabel = "OFFLINE FALLBACK"
            updateModelActivity(
                phase = "fallback",
                backend = "OFFLINE BRAIN",
                modelName = "radio-director",
                detail = "Offline radio-director active",
                startedAtMs = null,
                lastLatencyMs = totalMs
            )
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
        fun getModelState(): String = modelActivity.toJson()

        @JavascriptInterface
        fun getModelStatus(): String = modelStatusLabel

        @JavascriptInterface
        fun isPlaying(): Boolean = playing.get()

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

            val preview = prompt.trim().take(48)
            val startedAt = System.currentTimeMillis()

            if (modelLoaded.get() && !modelBusy.get()) {
                modelBusy.set(true)
                modelStatusLabel = "THINKING..."
                updateModelActivity(
                    phase = "thinking",
                    backend = "ON-DEVICE 0.8B",
                    modelName = loadedModelName,
                    detail = "Thinking: \"$preview\"...",
                    startedAtMs = startedAt
                )
                try {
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
                    updateModelActivity(
                        phase = "generating",
                        backend = "ON-DEVICE 0.8B",
                        modelName = loadedModelName,
                        detail = "Generating: \"$preview\"...",
                        startedAtMs = startedAt
                    )
                    val raw = LlamaBridge.nativeGenerate(sys, usr, 320)
                    val extracted = extractFirstJsonObject(raw)
                    if (extracted != null) {
                        val totalMs = System.currentTimeMillis() - startedAt
                        modelStatusLabel = "0.8B READY"
                        updateModelActivity(
                            phase = "ready",
                            backend = "ON-DEVICE 0.8B",
                            modelName = loadedModelName,
                            detail = "On-device 0.8B ready",
                            startedAtMs = null,
                            lastLatencyMs = totalMs
                        )
                        return extracted
                    }
                } catch (e: Exception) {
                    Log.w(TAG, "generateDirective SLM error; falling back offline", e)
                } finally {
                    modelBusy.set(false)
                }
            }

            updateModelActivity(
                phase = "thinking",
                backend = "OFFLINE BRAIN",
                modelName = "radio-director",
                detail = "Routing offline: \"$preview\"...",
                startedAtMs = startedAt
            )
            val offline = runOfflineFallback(prompt)
            val totalMs = System.currentTimeMillis() - startedAt
            modelStatusLabel = if (modelLoaded.get()) "0.8B READY" else "OFFLINE FALLBACK"
            updateModelActivity(
                phase = "fallback",
                backend = "OFFLINE BRAIN",
                modelName = "radio-director",
                detail = "Offline radio-director active",
                startedAtMs = null,
                lastLatencyMs = totalMs
            )
            return try {
                JSONObject(offline).optJSONObject("directive")?.toString() ?: offline
            } catch (_: Exception) {
                offline
            }
        }
    }
}
