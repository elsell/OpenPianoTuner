package org.openpianotuner.app.ui

import android.graphics.Bitmap
import android.graphics.Paint
import android.graphics.Rect
import android.graphics.RectF
import android.graphics.Typeface
import android.os.Build
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.input.pointer.PointerInputScope
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import org.openpianotuner.app.Picture
import org.openpianotuner.app.generated.DrawingHeight
import org.openpianotuner.app.generated.DrawingName
import org.openpianotuner.app.generated.LocalPalette
import org.openpianotuner.app.generated.Palette
import org.openpianotuner.app.generated.ScreenNode
import org.openpianotuner.app.generated.Touch
import org.openpianotuner.app.generated.TypeRole

/** The pictures now showing, and who shows them. Each picture is watched on its own, so a new one redraws nothing else. */
class Stage {
    private class Holder(val owner: Any, var width: Float, var height: Float)

    var placed: (DrawingName, Float, Float) -> Unit = { _, _, _ -> }
    private val pictures = DrawingName.entries.map { mutableStateOf<Picture?>(null) }
    /** A sheet can hold the same drawing as the screen under it. The core draws it for the newest, then for the one below again. */
    private val holders = DrawingName.entries.map { ArrayList<Holder>() }

    fun picture(name: DrawingName): Picture? = pictures[name.ordinal].value
    fun show(picture: Picture) {
        if (holders[picture.drawing.ordinal].isNotEmpty()) pictures[picture.drawing.ordinal].value = picture
    }
    fun place(owner: Any, name: DrawingName, width: Float, height: Float) {
        val all = holders[name.ordinal]
        val mine = all.find { it.owner === owner } ?: Holder(owner, width, height).also(all::add)
        mine.width = width
        mine.height = height
        if (mine === all.last()) placed(name, width, height)
    }
    fun leave(owner: Any, name: DrawingName) {
        val all = holders[name.ordinal]
        all.removeAll { it.owner === owner }
        val below = all.lastOrNull()
        if (below == null) pictures[name.ordinal].value = null
        placed(name, below?.width ?: 0f, below?.height ?: 0f)
    }
}
val LocalStage = staticCompositionLocalOf<Stage> { error("no stage") }

@Composable
fun DrawingView(node: ScreenNode.Drawing, modifier: Modifier) {
    val stage = LocalStage.current
    val palette = LocalPalette.current
    val density = LocalDensity.current
    val act = LocalAct.current
    val label = node.label.words()
    val owner = remember { Any() }
    val brush = remember { Brush() }
    val close by rememberUpdatedState(LocalZoomed.current)
    DisposableEffect(stage, node.name) { onDispose { stage.leave(owner, node.name) } }
    val sized = when (node.height) {
        // One that can be touched is as tall as a finger needs.
        DrawingHeight.Strip -> modifier.fillMaxWidth().height(if (node.action != null) Touch.least else if (LocalRoom.current.roomy) 44.dp else 36.dp)
        DrawingHeight.Short -> modifier.fillMaxWidth().height(120.dp)
        DrawingHeight.Medium -> modifier.fillMaxWidth().height(if (LocalRoom.current.short) 112.dp else 200.dp)
        DrawingHeight.Tall -> modifier.fillMaxWidth().height(280.dp)
        DrawingHeight.Fill -> modifier.least(if (LocalRoom.current.roomy) 72.dp else 48.dp).fillMaxSize()
    }
    val slide = node.slide
    val touched = node.action?.let { action ->
        sized.pointerInput(action, slide) {
            fun share(at: Float, of: Int) = (at / of).toDouble().coerceIn(0.0, 1.0)
            fun tap(at: Offset) = act(action.with("x", share(at.x, size.width)).with("y", share(at.y, size.height)))
            if (slide == null) detectTapGestures { tap(it) }
            else sliding(::tap) { act(slide.with("x", share(it.x, size.width))) }
        }
    } ?: sized
    val zoomed = node.zoom?.let { action ->
        touched.pointerInput(action) {
            zooming({ close }) { by, at, moved ->
                act(
                    action.with("by", by.toDouble())
                        .with("x", (at.x / size.width).toDouble()).with("y", (at.y / size.height).toDouble())
                        .with("dx", (moved.x / size.width).toDouble()).with("dy", (moved.y / size.height).toDouble())
                )
            }
        }
    } ?: touched
    Canvas(
        zoomed
            .onSizeChanged { with(density) { stage.place(owner, node.name, it.width.toDp().value, it.height.toDp().value) } }
            .semantics { contentDescription = label }
            .clipToBounds()
    ) {
        stage.picture(node.name)?.let { with(brush) { paint(it, palette) } }
    }
}

/** Tells where a finger lands, at once, and then wherever it goes until it lifts, also outside. */
private suspend fun PointerInputScope.sliding(lands: (Offset) -> Unit, moves: (Offset) -> Unit) = awaitEachGesture {
    val finger = awaitFirstDown()
    finger.consume()
    lands(finger.position)
    while (true) {
        val now = awaitPointerEvent().changes.firstOrNull { it.id == finger.id } ?: break
        if (!now.pressed) break
        if (now.position != now.previousPosition) moves(now.position)
        now.consume()
    }
}

/** Draws the strokes of a picture; core/crates/app/src/ink.rs says what each code means. */
private class Brush {
    private val path = Path()
    private val text = Paint(Paint.ANTI_ALIAS_FLAG or Paint.SUBPIXEL_TEXT_FLAG)
    private val faces = TypeRole.entries.map {
        if (Build.VERSION.SDK_INT >= 28) Typeface.create(Typeface.DEFAULT, it.weight.weight, false)
        else if (it.weight.weight >= 600) Typeface.DEFAULT_BOLD else Typeface.DEFAULT
    }
    /** How tall capitals and digits are, for each point of size: the eye centres words on those, not on the font's own box. */
    private val capitals = faces.map { face ->
        val box = Rect()
        Paint().apply { typeface = face; textSize = 100f }.getTextBounds("0", 0, 1, box)
        -box.top / 100f
    }
    private val smooth = Paint(Paint.FILTER_BITMAP_FLAG)
    private var heat: Bitmap? = null
    private var pixels = IntArray(0)
    /** The colours of heats from 0 to 1, for the palette they were made for. */
    private var warmth = IntArray(0)
    private var warmthOf: Palette? = null

    fun DrawScope.paint(picture: Picture, palette: Palette) {
        val s = picture.strokes
        val d = density
        // Words on a drawing have fixed places, so they follow the reader's text size only a little way.
        val larger = fontScale.coerceIn(1f, 1.25f)
        var i = 0
        fun next() = s[i++]
        fun point() = Offset(next() * d, next() * d)
        fun color(): Color = palette.all[next().toInt()].copy(alpha = next())
        fun trace(n: Int) = path.apply {
            rewind()
            repeat(n) { k -> point().let { if (k == 0) moveTo(it.x, it.y) else lineTo(it.x, it.y) } }
        }
        while (i < s.size) when (val code = next().toInt()) {
            1 -> {
                val color = color()
                val width = next() * d
                val dash = next() * d
                val line = trace(next().toInt())
                drawPath(line, color, style = Stroke(width, cap = if (dash > 0f) StrokeCap.Butt else StrokeCap.Round, join = StrokeJoin.Round, pathEffect = if (dash > 0f) PathEffect.dashPathEffect(floatArrayOf(dash, dash)) else null))
            }
            2 -> drawRoundRect(color(), point(), Size(next() * d, next() * d), CornerRadius(next() * d))
            3 -> {
                val color = color()
                val style = Stroke(next() * d)
                drawRoundRect(color, point(), Size(next() * d, next() * d), CornerRadius(next() * d), style)
            }
            4 -> {
                val color = color()
                val at = point()
                drawCircle(color, next() * d, at)
            }
            5 -> {
                val color = color()
                val style = Stroke(next() * d)
                val at = point()
                drawCircle(color, next() * d, at, style = style)
            }
            6 -> {
                text.color = color().toArgb()
                val role = TypeRole.entries[next().toInt()]
                text.typeface = faces[role.ordinal]
                text.fontFeatureSettings = if (role.digits) "tnum" else null
                text.textSize = next() * d * larger
                val at = point()
                val across = next()
                val down = next()
                val words = picture.words[next().toInt()]
                val line = if (down == 1f) at.y - text.textSize / 4 else at.y + text.textSize * capitals[role.ordinal] * (1 - down)
                drawContext.canvas.nativeCanvas.drawText(words, at.x - text.measureText(words) * across, line, text)
            }
            7 -> {
                val color = color()
                val shape = trace(next().toInt())
                shape.close()
                drawPath(shape, color)
            }
            8 -> {
                val box = RectF(next() * d, next() * d, 0f, 0f)
                box.right = box.left + next() * d
                box.bottom = box.top + next() * d
                val columns = next().toInt()
                val rows = next().toInt()
                if (pixels.size != columns * rows) pixels = IntArray(columns * rows)
                if (warmthOf !== palette) {
                    val steps = listOf(palette.heat0, palette.heat1, palette.heat2, palette.heat3, palette.heat4)
                    warmth = IntArray(256) { i -> (i / 255f * (steps.size - 1)).let { h -> h.toInt().coerceAtMost(steps.size - 2).let { lerp(steps[it], steps[it + 1], h - it).toArgb() } } }
                    warmthOf = palette
                }
                for (c in 0 until columns) for (r in 0 until rows) {
                    pixels[(rows - 1 - r) * columns + c] = warmth[(next().coerceIn(0f, 1f) * 255).toInt()]
                }
                val map = heat?.takeIf { it.width == columns && it.height == rows } ?: Bitmap.createBitmap(columns, rows, Bitmap.Config.ARGB_8888).also { heat = it }
                map.setPixels(pixels, 0, columns, 0, 0, columns, rows)
                drawContext.canvas.nativeCanvas.drawBitmap(map, Rect(0, 0, columns, rows), box, smooth)
            }
            9 -> {
                val at = point()
                drawContext.canvas.save()
                drawContext.canvas.clipRect(at.x, at.y, at.x + next() * d, at.y + next() * d)
            }
            10 -> drawContext.canvas.restore()
            11 -> {
                text.color = color().toArgb()
                text.fontFeatureSettings = null
                text.textSize = next() * d
                text.typeface = if (next() > 0f) Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD) else Typeface.SANS_SERIF
                val at = point()
                val wide = next() * d
                val words = picture.words[next().toInt()]
                // The letters are nearly those of the printed page, so a line is drawn no wider than it is there.
                text.textScaleX = (wide / text.measureText(words)).coerceIn(0.7f, 1f)
                drawContext.canvas.nativeCanvas.drawText(words, at.x, at.y, text)
                text.textScaleX = 1f
            }
            else -> error("no stroke $code")
        }
    }
}
