package org.openpianotuner.app.ui

import android.graphics.Bitmap
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.openpianotuner.app.generated.AppText
import org.openpianotuner.app.generated.IconName
import org.openpianotuner.app.generated.LocalPalette
import org.openpianotuner.app.generated.Radius
import org.openpianotuner.app.generated.ScreenNode
import org.openpianotuner.app.generated.Space
import org.openpianotuner.app.generated.TypeRole
import org.openpianotuner.app.generated.dp

/** Opens the picture of a photo, about this many pixels wide, and [kept] goes up whenever new ones were saved. */
interface Album {
    val kept: Int
    fun open(id: String, pixels: Int): Bitmap?
}
val LocalAlbum = staticCompositionLocalOf<Album> { error("no album") }

@Composable
fun PhotosView(node: ScreenNode.Photos, modifier: Modifier) {
    val p = LocalPalette.current
    val act = LocalAct.current
    val rows = LocalLive.current.rows(node.items)
    if (rows.isEmpty()) {
        node.empty?.let { Words(it.words(), TypeRole.Detail, p.textSecondary, modifier) }
        return
    }
    val action = node.action
    if (node.large.holds()) {
        Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(Space.S.dp)) {
            for (r in rows) BoxWithConstraints { Photo(r.id, r.title, maxWidth, whole = true, Modifier.fillMaxWidth()) }
        }
        return
    }
    BoxWithConstraints(modifier.fillMaxWidth()) {
        val gap = Space.S.dp
        val across = maxOf(3, ((maxWidth + gap) / (120.dp + gap)).toInt())
        val side = (maxWidth - gap * (across - 1)) / across
        FlowRow(horizontalArrangement = Arrangement.spacedBy(gap), verticalArrangement = Arrangement.spacedBy(Space.M.dp)) {
            for (r in rows) {
                val tap = if (action == null) Modifier else Modifier.clickable(role = Role.Button) { act(action.with("id", r.id)) }
                Column(Modifier.width(side).clip(RoundedCornerShape(Radius.control)).then(tap), verticalArrangement = Arrangement.spacedBy(Space.Xs.dp)) {
                    Photo(r.id, null, side, whole = false, Modifier.fillMaxWidth().aspectRatio(1f))
                    Words(r.title, TypeRole.Label, p.textSecondary, Modifier.padding(horizontal = Space.Xs.dp))
                }
            }
        }
    }
}

@Composable
private fun Photo(id: String, says: String?, wide: Dp, whole: Boolean, modifier: Modifier) {
    val p = LocalPalette.current
    val album = LocalAlbum.current
    val pixels = with(LocalDensity.current) { wide.roundToPx() }
    var picture by remember(id) { mutableStateOf<Bitmap?>(null) }
    var missing by remember(id) { mutableStateOf(false) }
    LaunchedEffect(id, pixels, album.kept) {
        if (picture == null) picture = withContext(Dispatchers.IO) { album.open(id, pixels) }
        missing = picture == null
    }
    val shape = Modifier.clip(RoundedCornerShape(Radius.control))
    val shown = picture
    if (shown != null) {
        return Image(shown.asImageBitmap(), says, modifier.then(shape).heightIn(max = if (whole) 560.dp else Dp.Unspecified), contentScale = if (whole) ContentScale.Fit else ContentScale.Crop)
    }
    Box(modifier.then(shape).background(p.surfaceSunken).heightIn(min = if (whole) 200.dp else 0.dp).semantics { says?.let { contentDescription = it } }, contentAlignment = Alignment.Center) {
        if (missing) Column(Modifier.padding(Space.S.dp), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(Space.Xs.dp)) {
            Symbol(IconName.Photo, tint = p.textMuted)
            Words(LocalLive.current.words(AppText.PhotoElsewhere), TypeRole.Label, p.textMuted, align = TextAlign.Center)
        }
    }
}
