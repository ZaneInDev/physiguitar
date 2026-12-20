package com.physiguitar.audio

import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioTrack
import android.os.Process
import com.physiguitar.model.GuitarState
import kotlin.concurrent.thread

/**
 * Low-latency JNI bridge to the Rust physical-modeling DSP backend (`libphysiguitar.so`).
 */
class AudioEngine(private val sampleRate: Int = 48_000) {

    private var nativeHandle: Long = 0L
    @Volatile
    private var isRunning: Boolean = false
    private var renderThread: Thread? = null
    private var audioTrack: AudioTrack? = null

    init {
        System.loadLibrary("physiguitar")
        nativeHandle = nativeCreate(sampleRate.toFloat())
    }

    fun start() {
        if (isRunning) return
        isRunning = true

        val minBufBytes = AudioTrack.getMinBufferSize(
            sampleRate,
            AudioFormat.CHANNEL_OUT_MONO,
            AudioFormat.ENCODING_PCM_FLOAT
        )
        val bufferFrames = (minBufBytes / 4).coerceAtLeast(256)
        val chunkFrames = 192 // ~4.0 ms block at 48 kHz

        audioTrack = AudioTrack.Builder()
            .setAudioAttributes(
                AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_MEDIA)
                    .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
                    .build()
            )
            .setAudioFormat(
                AudioFormat.Builder()
                    .setEncoding(AudioFormat.ENCODING_PCM_FLOAT)
                    .setSampleRate(sampleRate)
                    .setChannelMask(AudioFormat.CHANNEL_OUT_MONO)
                    .build()
            )
            .setBufferSizeInBytes(bufferFrames * 4)
            .setPerformanceMode(AudioTrack.PERFORMANCE_MODE_LOW_LATENCY)
            .build()

        audioTrack?.play()

        renderThread = thread(start = true, name = "PhysiGuitar-Audio") {
            Process.setThreadPriority(Process.THREAD_PRIORITY_URGENT_AUDIO)
            val pcm = FloatArray(chunkFrames)
            while (isRunning) {
                val handle = nativeHandle
                if (handle != 0L) {
                    nativeRenderAudio(handle, pcm, chunkFrames)
                }
                audioTrack?.write(pcm, 0, chunkFrames, AudioTrack.WRITE_BLOCKING)
            }
        }
    }

    fun stop() {
        isRunning = false
        renderThread?.join(250)
        renderThread = null
        audioTrack?.stop()
        audioTrack?.release()
        audioTrack = null
    }

    fun release() {
        stop()
        if (nativeHandle != 0L) {
            nativeDestroy(nativeHandle)
            nativeHandle = 0L
        }
    }

    fun pluck(stringIdx: Int, fret: Float, velocity: Float = 0.85f) {
        if (nativeHandle != 0L) {
            nativePluck(nativeHandle, stringIdx, fret, velocity)
        }
    }

    fun setFret(stringIdx: Int, fret: Float, slide: Boolean) {
        if (nativeHandle != 0L) {
            nativeSetFret(nativeHandle, stringIdx, fret, slide)
        }
    }

    fun setBend(stringIdx: Int, semitones: Float) {
        if (nativeHandle != 0L) {
            nativeSetBend(nativeHandle, stringIdx, semitones)
        }
    }

    fun muteAll() {
        if (nativeHandle != 0L) {
            nativeMuteAll(nativeHandle)
        }
    }

    fun syncState(state: GuitarState) {
        if (nativeHandle == 0L) return

        nativeSetTuning(nativeHandle, state.tuning.freqs)

        nativeUpdateArticulation(
            nativeHandle,
            state.articulation.ordinal,
            state.palmMute,
            state.palmMuteAmount,
            state.legatoEnabled,
            state.slideMode,
            state.harmonicMode.ordinal,
            state.vibratoEnabled,
            state.vibratoRateHz,
            state.vibratoDepthCents,
            state.pickPosition,
            state.pickHardness,
            state.pickAngleScrape,
            state.fretBuzzAmount
        )

        nativeUpdatePickupPhysics(
            nativeHandle,
            state.pickupSelector.ordinal,
            state.neckType.ordinal,
            state.bridgeType.ordinal,
            state.coilSplit,
            state.neckPos,
            state.bridgePos,
            state.poleDistanceMm,
            state.apertureWidthMm,
            state.inductanceH,
            state.resistanceOhm,
            state.coilCapPf,
            state.cableCapPf,
            state.volumePot,
            state.tonePot,
            state.toneCapNf,
            state.mainsHumEnabled,
            state.mainsHum60Hz
        )

        nativeUpdateStringAndAmp(
            nativeHandle,
            state.stringDamping,
            state.stiffnessB,
            state.scaleLengthMm,
            state.bodyType.ordinal,
            state.preampDrive,
            state.presence,
            state.masterVolume
        )

        val tg = state.tankG
        nativeUpdateTankG(
            nativeHandle,
            tg.enabled,
            tg.noiseGateThreshold,
            tg.ampEnabled,
            tg.ampType.ordinal,
            tg.ampGain,
            tg.ampTreble,
            tg.ampMiddle,
            tg.ampBass,
            tg.ampVolume,
            tg.modEnabled,
            tg.modType.ordinal,
            tg.modFx,
            tg.modSpeed,
            tg.delayEnabled,
            tg.delayType.ordinal,
            tg.delayMix,
            tg.delayTime,
            tg.reverbEnabled,
            tg.reverbType.ordinal,
            tg.reverbDecay,
            tg.reverbMix,
            tg.cabType.ordinal,
            tg.masterVolume
        )
    }

    fun readScope(dst: FloatArray) {
        if (nativeHandle != 0L) {
            nativeGetScope(nativeHandle, dst)
        }
    }

    fun readPickupDiagnostics(): Pair<Float, Float> {
        if (nativeHandle == 0L) return 0f to 0f
        val diag = FloatArray(2)
        nativeGetPickupDiagnostics(nativeHandle, diag)
        return diag[0] to diag[1]
    }

    // Native Rust JNI methods
    private external fun nativeCreate(sampleRate: Float): Long
    private external fun nativeDestroy(ptr: Long)
    private external fun nativePluck(ptr: Long, stringIdx: Int, fret: Float, velocity: Float)
    private external fun nativeSetFret(ptr: Long, stringIdx: Int, fret: Float, slide: Boolean)
    private external fun nativeSetBend(ptr: Long, stringIdx: Int, semitones: Float)
    private external fun nativeMuteString(ptr: Long, stringIdx: Int)
    private external fun nativeMuteAll(ptr: Long)
    private external fun nativeSetTuning(ptr: Long, freqs: FloatArray)

    private external fun nativeUpdateArticulation(
        ptr: Long,
        articulationMode: Int,
        palmMute: Boolean,
        palmMuteAmount: Float,
        legatoEnabled: Boolean,
        slideMode: Boolean,
        harmonicMode: Int,
        vibratoEnabled: Boolean,
        vibratoRateHz: Float,
        vibratoDepthCents: Float,
        pickPosition: Float,
        pickHardness: Float,
        pickAngleScrape: Float,
        fretBuzzAmount: Float
    )

    private external fun nativeUpdatePickupPhysics(
        ptr: Long,
        selector: Int,
        neckType: Int,
        bridgeType: Int,
        coilSplit: Boolean,
        neckPos: Float,
        bridgePos: Float,
        poleDistanceMm: Float,
        apertureWidthMm: Float,
        inductanceH: Float,
        resistanceOhm: Float,
        coilCapPf: Float,
        cableCapPf: Float,
        volumePot: Float,
        tonePot: Float,
        toneCapNf: Float,
        mainsHumEnabled: Boolean,
        mainsHum60hz: Boolean
    )

    private external fun nativeUpdateStringAndAmp(
        ptr: Long,
        stringDamping: Float,
        stiffnessB: Float,
        scaleLengthMm: Float,
        bodyType: Int,
        preampDrive: Float,
        presence: Float,
        masterVolume: Float
    )

    private external fun nativeUpdateTankG(
        ptr: Long,
        enabled: Boolean,
        noiseGateThreshold: Float,
        ampEnabled: Boolean,
        ampType: Int,
        ampGain: Float,
        ampTreble: Float,
        ampMiddle: Float,
        ampBass: Float,
        ampVolume: Float,
        modEnabled: Boolean,
        modType: Int,
        modFx: Float,
        modSpeed: Float,
        delayEnabled: Boolean,
        delayType: Int,
        delayMix: Float,
        delayTime: Float,
        reverbEnabled: Boolean,
        reverbType: Int,
        reverbDecay: Float,
        reverbMix: Float,
        cabType: Int,
        masterVolume: Float
    )

    private external fun nativeRenderAudio(ptr: Long, outputBuffer: FloatArray, numFrames: Int)
    private external fun nativeGetScope(ptr: Long, scopeOut: FloatArray)
    private external fun nativeGetPickupDiagnostics(ptr: Long, outArr: FloatArray)
}
