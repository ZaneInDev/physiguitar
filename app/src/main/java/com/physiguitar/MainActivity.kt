package com.physiguitar

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.Surface
import androidx.compose.ui.Modifier
import com.physiguitar.audio.AudioEngine
import com.physiguitar.ui.screens.GuitarStudioScreen
import com.physiguitar.ui.theme.ObsidianBg
import com.physiguitar.ui.theme.PhysiGuitarTheme

class MainActivity : ComponentActivity() {

    private lateinit var audioEngine: AudioEngine

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()

        audioEngine = AudioEngine(sampleRate = 48_000)
        audioEngine.start()

        setContent {
            PhysiGuitarTheme {
                Surface(
                    modifier = Modifier.fillMaxSize(),
                    color = ObsidianBg
                ) {
                    GuitarStudioScreen(audioEngine = audioEngine)
                }
            }
        }
    }

    override fun onPause() {
        super.onPause()
        audioEngine.stop()
    }

    override fun onResume() {
        super.onResume()
        if (::audioEngine.isInitialized) {
            audioEngine.start()
        }
    }

    override fun onDestroy() {
        super.onDestroy()
        if (::audioEngine.isInitialized) {
            audioEngine.release()
        }
    }
}
