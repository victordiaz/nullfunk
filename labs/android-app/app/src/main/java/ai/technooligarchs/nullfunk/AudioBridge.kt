package ai.technooligarchs.nullfunk

import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioTrack
import android.os.Process
import java.util.concurrent.atomic.AtomicBoolean

object AudioBridge {
    init {
        System.loadLibrary("nullfunk_android")
    }

    external fun nativeInit(sampleRate: Int)
    external fun nativeSetPlaying(playing: Boolean)
    external fun nativeRenderPcm(outBuffer: FloatArray)
    external fun nativeApplyDirective(json: String): String
    external fun nativeGetSnapshot(): String
    external fun nativeSetMacro(name: String, value: Float)

    private const val SAMPLE_RATE = 44100
    private const val FRAMES_PER_CHUNK = 512

    private val running = AtomicBoolean(false)
    private var audioThread: Thread? = null

    fun ensureStarted() {
        nativeInit(SAMPLE_RATE)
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

    fun shutdown() {
        running.set(false)
        nativeSetPlaying(false)
        audioThread?.join(500)
        audioThread = null
    }
}
