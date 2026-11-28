package ai.technooligarchs.nullfunk

import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.net.Uri
import android.os.Bundle
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.*
import androidx.activity.result.contract.ActivityResultContracts
import androidx.appcompat.app.AppCompatActivity
import org.json.JSONObject
import java.io.File
import java.util.concurrent.Executors

class MainActivity : AppCompatActivity() {

    companion object {
        private const val MODEL_FILENAME = "nullfunk-dj-v1-0.8b.gguf"
        private val DJ_SYSTEM_PROMPT = """
You are NULLFUNK NF-01, an autonomous post-apocalyptic underground FM radio DJ and live synthesizer director. Given a listener request (or autonomous shift trigger) and the current radio station state, output a single raw JSON DjDirective object that steers the endless generative audio engine.

Strict schema:
{
  "station_name": string (non-empty, <= 64 chars, evocative salvage/post-apocalyptic station name),
  "dj_log": string (non-empty, <= 200 chars, short atmospheric post-apocalyptic DJ broadcast transmission),
  "genre": "berlin-techno" | "acid-house" | "melodic-techno" | "dub-techno" | "house" | "lofi-hiphop" | "dubstep" | "trap" | "drum-and-bass" | "synthwave" | "rock" | "jazz" | "classical" | "ambient",
  "frequency_mhz": number (87.5..=108.0),
  "bpm": integer (55..=180 matching the chosen genre),
  "key": string (non-empty musical key e.g. "F minor", "C major"),
  "energy": number (0.0..=1.0),
  "mutation_rate": number (0.0..=1.0),
  "filter_mode": "low_pass" | "high_pass" | "band_pass" | "notch",
  "filter_cutoff": number (80.0..=18000.0),
  "filter_resonance": number (0.0..=0.85),
  "radio_static": number (0.0..=1.0),
  "tape_wear": number (0.0..=1.0),
  "delay_mix": number (0.0..=1.0),
  "reverb_mix": number (0.0..=1.0),
  "transition_bars": integer (1..=8),
  "muted_roles": array of subset of ["drums","bass","chords","pad","arp","lead","dub-stab"]
}

Rules:
- Match frequency_mhz, bpm, key, filter, and texture to the requested mood and genre.
- Keep dj_log evocative, concise, and in-character as a solar-powered bunker pirate radio AI.
- Output ONLY the raw JSON object. No markdown fences, no commentary.
        """.trimIndent()
    }

    private val worker = Executors.newSingleThreadExecutor()
    private var playing = false
    private var modelLoaded = false
    private var currentFreq = 94.2
    private var currentGenre = "berlin-techno"
    private var currentBpm = 132
    private var currentKey = "F minor"
    private var currentEnergy = 0.78

    private lateinit var statusPill: TextView
    private lateinit var freqText: TextView
    private lateinit var stationText: TextView
    private lateinit var metaText: TextView
    private lateinit var djLogText: TextView
    private lateinit var latencyText: TextView
    private lateinit var playBtn: Button
    private lateinit var loadBtn: Button
    private lateinit var promptInput: EditText
    private lateinit var sendBtn: Button

    private val pickModelLauncher = registerForActivityResult(
        ActivityResultContracts.OpenDocument()
    ) { uri: Uri? ->
        if (uri != null) importAndLoadModel(uri)
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        AudioBridge.ensureStarted()
        setContentView(buildUi())
        refreshSnapshot()
        tryAutoLoadModel()
    }

    override fun onDestroy() {
        super.onDestroy()
        if (isFinishing) {
            AudioBridge.shutdown()
            worker.execute { LlamaBridge.nativeUnload() }
            worker.shutdown()
        }
    }

    private fun dp(v: Int): Int =
        TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, v.toFloat(), resources.displayMetrics).toInt()

    private fun cardBg(color: Int, radius: Int = 12): GradientDrawable = GradientDrawable().apply {
        setColor(color)
        cornerRadius = dp(radius).toFloat()
    }

    private fun buildUi(): View {
        val scroll = ScrollView(this).apply {
            setBackgroundColor(Color.parseColor("#0A0B0C"))
            isFillViewport = true
            fitsSystemWindows = true
        }
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(20), dp(40), dp(20), dp(28))
        }
        scroll.addView(root)

        // Header
        val header = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
        }
        val title = TextView(this).apply {
            text = "NULLFUNK NF-01"
            setTextColor(Color.parseColor("#E6E6E2"))
            textSize = 16f
            typeface = Typeface.MONOSPACE
            layoutParams = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f)
        }
        statusPill = TextView(this).apply {
            text = "NO MODEL"
            setTextColor(Color.parseColor("#FF6A13"))
            textSize = 11f
            typeface = Typeface.MONOSPACE
            setPadding(dp(10), dp(4), dp(10), dp(4))
            background = cardBg(Color.parseColor("#18191B"), 20)
        }
        header.addView(title)
        header.addView(statusPill)
        root.addView(header)

        // OLED readout card
        val oled = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            background = cardBg(Color.parseColor("#111316"), 14)
            setPadding(dp(18), dp(18), dp(18), dp(18))
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT
            ).apply { topMargin = dp(16) }
        }
        freqText = TextView(this).apply {
            text = "94.2 MHz"
            setTextColor(Color.parseColor("#22C55E"))
            textSize = 32f
            typeface = Typeface.MONOSPACE
        }
        stationText = TextView(this).apply {
            text = "BUNKER 04 // BERLIN DUST"
            setTextColor(Color.parseColor("#F0F0EC"))
            textSize = 14f
            typeface = Typeface.MONOSPACE
            setPadding(0, dp(4), 0, 0)
        }
        metaText = TextView(this).apply {
            text = "berlin-techno · 132 BPM · F minor"
            setTextColor(Color.parseColor("#8A8E94"))
            textSize = 12f
            typeface = Typeface.MONOSPACE
            setPadding(0, dp(4), 0, 0)
        }
        djLogText = TextView(this).apply {
            text = "Signal idle. Press PLAY and send a mood to the local 0.8B DJ."
            setTextColor(Color.parseColor("#C7CBD1"))
            textSize = 13f
            setPadding(0, dp(12), 0, 0)
        }
        latencyText = TextView(this).apply {
            text = ""
            setTextColor(Color.parseColor("#6B7078"))
            textSize = 11f
            typeface = Typeface.MONOSPACE
            setPadding(0, dp(8), 0, 0)
        }
        oled.addView(freqText)
        oled.addView(stationText)
        oled.addView(metaText)
        oled.addView(djLogText)
        oled.addView(latencyText)
        root.addView(oled)

        // Transport + Load GGUF row
        val controls = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT
            ).apply { topMargin = dp(14) }
        }
        playBtn = makeButton("PLAY", "#22C55E", "#0A0B0C").apply {
            layoutParams = LinearLayout.LayoutParams(0, dp(48), 1f).apply { marginEnd = dp(8) }
            setOnClickListener { togglePlay() }
        }
        loadBtn = makeButton("LOAD .GGUF", "#1D2024", "#E6E6E2").apply {
            layoutParams = LinearLayout.LayoutParams(0, dp(48), 1f).apply { marginStart = dp(8) }
            setOnClickListener { pickModelLauncher.launch(arrayOf("*/*")) }
        }
        controls.addView(playBtn)
        controls.addView(loadBtn)
        root.addView(controls)

        // Prompt input row
        val promptRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT
            ).apply { topMargin = dp(16) }
        }
        promptInput = EditText(this).apply {
            hint = "Ask the DJ (e.g. salty green, 3 AM ash rain)"
            setHintTextColor(Color.parseColor("#5C6168"))
            setTextColor(Color.parseColor("#F0F0EC"))
            textSize = 14f
            background = cardBg(Color.parseColor("#16181C"), 10)
            setPadding(dp(14), dp(12), dp(14), dp(12))
            layoutParams = LinearLayout.LayoutParams(0, dp(48), 1f).apply { marginEnd = dp(8) }
        }
        sendBtn = makeButton("SEND", "#FF6A13", "#0A0B0C").apply {
            layoutParams = LinearLayout.LayoutParams(dp(84), dp(48))
            setOnClickListener {
                val p = promptInput.text.toString().trim()
                if (p.isNotEmpty()) runPrompt(p)
            }
        }
        promptRow.addView(promptInput)
        promptRow.addView(sendBtn)
        root.addView(promptRow)

        // Quick preset chips
        val chips = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT
            ).apply { topMargin = dp(10) }
        }
        listOf("salty green", "spicy berlin", "3 AM ash rain", "drop drums").forEachIndexed { idx, label ->
            val chip = TextView(this).apply {
                text = label
                setTextColor(Color.parseColor("#AEB3BA"))
                textSize = 11f
                typeface = Typeface.MONOSPACE
                gravity = Gravity.CENTER
                background = cardBg(Color.parseColor("#16181C"), 8)
                setPadding(dp(8), dp(8), dp(8), dp(8))
                layoutParams = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply {
                    if (idx > 0) marginStart = dp(6)
                }
                setOnClickListener {
                    promptInput.setText(label)
                    runPrompt(label)
                }
            }
            chips.addView(chip)
        }
        root.addView(chips)

        // 4 live DSP sliders
        val sliderCard = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            background = cardBg(Color.parseColor("#111316"), 14)
            setPadding(dp(16), dp(14), dp(16), dp(14))
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT
            ).apply { topMargin = dp(18) }
        }
        listOf(
            Triple("ENERGY", "energy", 75),
            Triple("STATIC", "radio_static", 15),
            Triple("TAPE", "tape_wear", 25),
            Triple("RAIN", "rain", 35)
        ).forEach { (label, key, initial) ->
            val row = LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL
                gravity = Gravity.CENTER_VERTICAL
                setPadding(0, dp(6), 0, dp(6))
            }
            val lbl = TextView(this).apply {
                text = label
                setTextColor(Color.parseColor("#8A8E94"))
                textSize = 11f
                typeface = Typeface.MONOSPACE
                layoutParams = LinearLayout.LayoutParams(dp(64), ViewGroup.LayoutParams.WRAP_CONTENT)
            }
            val bar = SeekBar(this).apply {
                max = 100
                progress = initial
                layoutParams = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f)
                setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
                    override fun onProgressChanged(sb: SeekBar?, p: Int, fromUser: Boolean) {
                        if (fromUser) AudioBridge.nativeSetMacro(key, p / 100f)
                    }
                    override fun onStartTrackingTouch(sb: SeekBar?) {}
                    override fun onStopTrackingTouch(sb: SeekBar?) {}
                })
            }
            row.addView(lbl)
            row.addView(bar)
            sliderCard.addView(row)
        }
        root.addView(sliderCard)

        return scroll
    }

    private fun makeButton(label: String, bgHex: String, fgHex: String): Button = Button(this).apply {
        text = label
        setTextColor(Color.parseColor(fgHex))
        textSize = 12f
        typeface = Typeface.MONOSPACE
        background = cardBg(Color.parseColor(bgHex), 10)
    }

    private fun togglePlay() {
        playing = !playing
        AudioBridge.nativeSetPlaying(playing)
        playBtn.text = if (playing) "STOP" else "PLAY"
        playBtn.background = cardBg(Color.parseColor(if (playing) "#FF6A13" else "#22C55E"), 10)
    }

    private fun tryAutoLoadModel() {
        val candidates = listOfNotNull(
            getExternalFilesDir(null)?.let { File(it, MODEL_FILENAME) },
            File(filesDir, MODEL_FILENAME),
            File("/sdcard/Download/$MODEL_FILENAME")
        )
        val found = candidates.firstOrNull { it.exists() && it.canRead() && it.length() > 10_000_000L }
        if (found != null) {
            loadModelFromPath(found.absolutePath)
        }
    }

    private fun importAndLoadModel(uri: Uri) {
        statusPill.text = "COPYING..."
        loadBtn.isEnabled = false
        worker.execute {
            try {
                val dest = File(getExternalFilesDir(null) ?: filesDir, MODEL_FILENAME)
                contentResolver.openInputStream(uri)?.use { input ->
                    dest.outputStream().use { output -> input.copyTo(output, 1024 * 1024) }
                }
                loadModelFromPath(dest.absolutePath)
            } catch (e: Exception) {
                runOnUiThread {
                    statusPill.text = "COPY ERR"
                    djLogText.text = "Could not import model: ${e.message}"
                    loadBtn.isEnabled = true
                }
            }
        }
    }

    private fun loadModelFromPath(path: String) {
        runOnUiThread {
            statusPill.text = "LOADING..."
            loadBtn.isEnabled = false
        }
        worker.execute {
            val t0 = System.currentTimeMillis()
            val ok = LlamaBridge.nativeLoadModel(path)
            val dt = System.currentTimeMillis() - t0
            runOnUiThread {
                modelLoaded = ok
                loadBtn.isEnabled = true
                if (ok) {
                    statusPill.text = "0.8B READY"
                    statusPill.setTextColor(Color.parseColor("#22C55E"))
                    latencyText.text = "Model loaded in ${dt} ms"
                } else {
                    statusPill.text = "LOAD FAIL"
                    statusPill.setTextColor(Color.parseColor("#FF6A13"))
                    djLogText.text = "Failed to load GGUF at $path"
                }
            }
        }
    }

    private fun runPrompt(request: String) {
        if (!modelLoaded) {
            djLogText.text = "Load $MODEL_FILENAME first (tap LOAD .GGUF or adb push it to the app folder)."
            return
        }
        sendBtn.isEnabled = false
        latencyText.text = "Thinking on-device..."
        val userPrompt = "State: %.1f MHz | %s | %d BPM | %s | energy=%.2f | weather=AshRain\nRequest: %s"
            .format(currentFreq, currentGenre, currentBpm, currentKey, currentEnergy, request)

        worker.execute {
            val t0 = System.currentTimeMillis()
            val raw = LlamaBridge.nativeGenerate(DJ_SYSTEM_PROMPT, userPrompt, 320)
            val genMs = System.currentTimeMillis() - t0
            val snapJson = AudioBridge.nativeApplyDirective(raw)
            runOnUiThread {
                sendBtn.isEnabled = true
                if (!playing) togglePlay()
                applySnapshotJson(snapJson, genMs, raw)
            }
        }
    }

    private fun refreshSnapshot() {
        applySnapshotJson(AudioBridge.nativeGetSnapshot(), null, null)
    }

    private fun applySnapshotJson(jsonStr: String, genMs: Long?, raw: String?) {
        try {
            val obj = JSONObject(jsonStr)
            if (obj.has("error")) {
                djLogText.text = "Engine error: ${obj.optString("error")}\nRaw: ${raw?.take(140) ?: ""}"
                return
            }
            currentFreq = obj.optDouble("frequency_mhz", currentFreq)
            currentGenre = obj.optString("genre", currentGenre)
            currentBpm = obj.optDouble("bpm", currentBpm.toDouble()).toInt()
            currentKey = obj.optString("key", currentKey)
            currentEnergy = obj.optDouble("energy", currentEnergy)

            freqText.text = "%.1f MHz".format(currentFreq)
            stationText.text = obj.optString("station_name", "NULLFUNK NF-01")
            metaText.text = "$currentGenre · $currentBpm BPM · $currentKey"
            val log = obj.optString("dj_log", "")
            if (log.isNotEmpty()) djLogText.text = log
            if (genMs != null) {
                latencyText.text = "On-device 0.8B · ${genMs} ms"
            }
        } catch (e: Exception) {
            djLogText.text = "Parse error: ${e.message}"
        }
    }
}
