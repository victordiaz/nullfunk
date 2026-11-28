package ai.technooligarchs.nullfunk

import android.content.Context
import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioTrack
import android.os.Process
import android.util.Log
import org.json.JSONObject
import java.io.IOException
import java.util.concurrent.atomic.AtomicBoolean

object AudioBridge {
    private const val TAG = "NullfunkAudio"
    private const val BUNDLED_SF2_ASSET = "TimGM6mb.sf2"

    init {
        System.loadLibrary("nullfunk_android")
    }

    external fun nativeInit(sampleRate: Int)
    external fun nativeSetPlaying(playing: Boolean)
    external fun nativeRenderPcm(out: FloatArray)
    external fun nativeApplyDirective(json: String): String
    external fun nativeGetSnapshot(): String
    external fun nativeSetMacro(name: String, value: Float)
    external fun nativeDirectOffline(prompt: String): String
    external fun nativeBuildPrompt(prompt: String): String
    external fun nativeSetGenre(genre: String): String
    external fun nativeTune(freqMhz: Float): String
    external fun nativeLoadSf2(bytes: ByteArray): String

    private const val SAMPLE_RATE = 44100
    private const val FRAMES_PER_CHUNK = 512

    private val running = AtomicBoolean(false)
    private val sf2Loaded = AtomicBoolean(false)
    private var audioThread: Thread? = null

    fun ensureStarted(context: Context? = null) {
        nativeInit(SAMPLE_RATE)
        if (context != null) {
            loadBundledSoundFontIfPresent(context)
        }
        if (!running.compareAndSet(false, true)) return
        audioThread = Thread({
            Process.setThreadPriority(Process.THREAD_PRIORITY_AUDIO)
            val minBuf = AudioTrack.getMinBufferSize(
                SAMPLE_RATE,
                AudioFormat.CHANNEL_OUT_STEREO,
                AudioFormat.ENCODING_PCM_FLOAT
            ).coerceAtLeast(FRAMES_PER_CHUNK * 2 * 4)

            val track = AudioTrack.Builder()
                .setAudioAttributes(
                    AudioAttributes.Builder()
                        .setUsage(AudioAttributes.USAGE_MEDIA)
                        .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
                        .build()
                )
                .setAudioFormat(
                    AudioFormat.Builder()
                        .setEncoding(AudioFormat.ENCODING_PCM_FLOAT)
                        .setSampleRate(SAMPLE_RATE)
                        .setChannelMask(AudioFormat.CHANNEL_OUT_STEREO)
                        .build()
                )
                .setTransferMode(AudioTrack.MODE_STREAM)
                .setBufferSizeInBytes(minBuf * 2)
                .build()

            val pcm = FloatArray(FRAMES_PER_CHUNK * 2)
            track.play()
            try {
                while (running.get()) {
                    nativeRenderPcm(pcm)
                    track.write(pcm, 0, pcm.size, AudioTrack.WRITE_BLOCKING)
                }
            } finally {
                track.stop()
                track.release()
            }
        }, "nullfunk-audio").apply { start() }
    }

    /**
     * Loads `TimGM6mb.sf2` from Android assets into the Rust audio engine if bundled.
     * Gracefully no-ops if the SoundFont asset is not packaged in the APK.
     */
    fun loadBundledSoundFontIfPresent(context: Context): Boolean {
        if (sf2Loaded.get()) return true
        return try {
            val bytes = context.assets.open(BUNDLED_SF2_ASSET).use { it.readBytes() }
            if (bytes.isEmpty()) return false
            val res = nativeLoadSf2(bytes)
            val ok = try {
                JSONObject(res).optBoolean("ok", false)
            } catch (_: Exception) {
                false
            }
            if (ok) {
                sf2Loaded.set(true)
                Log.i(TAG, "Loaded bundled SoundFont $BUNDLED_SF2_ASSET (${bytes.size} bytes)")
            } else {
                Log.w(TAG, "Failed to load bundled SoundFont $BUNDLED_SF2_ASSET: $res")
            }
            ok
        } catch (_: IOException) {
            // Optional asset not bundled; pure procedural synthesis remains active.
            false
        }
    }

    fun shutdown() {
        running.set(false)
        nativeSetPlaying(false)
        audioThread?.join(500)
        audioThread = null
    }
}
