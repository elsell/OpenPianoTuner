package org.openpianotuner.app.ui

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.MotionScheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.compositeOver
import org.openpianotuner.app.generated.LocalPalette
import org.openpianotuner.app.generated.Palette

/** The palette, once, as Material names it. Material's own controls then come out in OpenPianoTuner's colours. */
@Composable
fun OpenPianoTunerTheme(dark: Boolean, content: @Composable () -> Unit) {
    val p = if (dark) Palette.dark else Palette.light
    val colors = remember(dark) {
        val chosen = p.accent.wash(p.surface)
        (if (dark) darkColorScheme() else lightColorScheme()).copy(
            primary = p.accent, onPrimary = p.onAccent, primaryContainer = chosen, onPrimaryContainer = p.text, inversePrimary = p.accent,
            secondary = p.accent, onSecondary = p.onAccent, secondaryContainer = chosen, onSecondaryContainer = p.text,
            tertiary = p.accent, onTertiary = p.onAccent, tertiaryContainer = chosen, onTertiaryContainer = p.text,
            background = p.background, onBackground = p.text, surface = p.background, onSurface = p.text,
            surfaceVariant = p.surfaceSunken, onSurfaceVariant = p.textSecondary, surfaceTint = p.surface,
            surfaceBright = p.surface, surfaceDim = p.surfaceSunken,
            surfaceContainerLowest = p.surface, surfaceContainerLow = p.background, surfaceContainer = p.surface,
            surfaceContainerHigh = p.surface, surfaceContainerHighest = p.surfaceSunken,
            inverseSurface = p.inverse, inverseOnSurface = p.onInverse,
            error = p.off, onError = p.onInverse, errorContainer = p.off.wash(p.surface), onErrorContainer = p.off,
            outline = p.textMuted, outlineVariant = p.line,
        )
    }
    MaterialTheme(colorScheme = colors, motionScheme = MotionScheme.expressive()) {
        CompositionLocalProvider(LocalPalette provides p, content = content)
    }
}

/** A thin wash of this colour over another, for the ground behind something that has a tone. */
fun Color.wash(over: Color): Color = copy(alpha = 0.14f).compositeOver(over)
