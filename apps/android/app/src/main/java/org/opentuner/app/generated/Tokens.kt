// Generated from design/. Change it there, then run `npm run generate`.

package org.opentuner.app.generated

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** The only colours in the app. */
class Palette(val background: Color, val surface: Color, val surfaceSunken: Color, val line: Color, val text: Color, val textSecondary: Color, val textMuted: Color, val accent: Color, val onAccent: Color, val good: Color, val near: Color, val off: Color, val inverse: Color, val scrim: Color, val onInverse: Color, val heat0: Color, val heat1: Color, val heat2: Color, val heat3: Color, val heat4: Color, val paper: Color, val print: Color) {
    /** Drawings from the core name colours by position. */
    val all: List<Color> = listOf(background, surface, surfaceSunken, line, text, textSecondary, textMuted, accent, onAccent, good, near, off, inverse, scrim, onInverse, heat0, heat1, heat2, heat3, heat4, paper, print)
    companion object {
        val light = Palette(Color(0xFFF4F4F1), Color(0xFFFFFFFF), Color(0xFFEAEAE6), Color(0xFFD9D9D4), Color(0xFF141516), Color(0xFF53575B), Color(0xFF6B6F73), Color(0xFF1B5FBF), Color(0xFFFFFFFF), Color(0xFF14763A), Color(0xFF9C5400), Color(0xFFC1231B), Color(0xFF141516), Color(0xFF141516), Color(0xFFFFFFFF), Color(0xFF0E1011), Color(0xFF143C6E), Color(0xFF1E9696), Color(0xFFE6C35C), Color(0xFFFFFFF0), Color(0xFFFFFFFF), Color(0xFF0E1011))
        val dark = Palette(Color(0xFF0B0C0D), Color(0xFF17191B), Color(0xFF101213), Color(0xFF2C3034), Color(0xFFF1F1EE), Color(0xFFA9ADB1), Color(0xFF82878C), Color(0xFF6FA8FF), Color(0xFF08111F), Color(0xFF46C262), Color(0xFFE6A63C), Color(0xFFFF6257), Color(0xFFF1F1EE), Color(0xFF000000), Color(0xFF0B0C0D), Color(0xFF0E1011), Color(0xFF143C6E), Color(0xFF1E9696), Color(0xFFE6C35C), Color(0xFFFFFFF0), Color(0xFFFFFFFF), Color(0xFF0E1011))
    }
}
val LocalPalette = staticCompositionLocalOf { Palette.light }

fun Tone.color(p: Palette): Color = when (this) {
    Tone.Plain -> p.text
    Tone.Secondary -> p.textSecondary
    Tone.Muted -> p.textMuted
    Tone.Accent -> p.accent
    Tone.Good -> p.good
    Tone.Near -> p.near
    Tone.Off -> p.off
}
val Space.dp: Dp get() = when (this) {
    Space.None -> 0.dp
    Space.Xs -> 4.dp
    Space.S -> 8.dp
    Space.M -> 12.dp
    Space.L -> 16.dp
    Space.Xl -> 24.dp
}
object Radius { val control = 10.dp; val panel = 16.dp }
object Touch { val least = 48.dp } // Android's own least size is 48

/** Text roles, on Material's own type scale. `size` is what drawings and shrink-to-fit text start from. */
enum class TypeRole(val size: Float, val weight: FontWeight, val digits: Boolean) {
    Note(144f, FontWeight.Bold, false),
    Reading(96f, FontWeight.SemiBold, true),
    Amount(44f, FontWeight.Bold, true),
    Title(22f, FontWeight.Bold, false),
    Headline(17f, FontWeight.SemiBold, false),
    Value(17f, FontWeight.SemiBold, true),
    Body(16f, FontWeight.Normal, false),
    Detail(14f, FontWeight.Normal, false),
    Label(12f, FontWeight.SemiBold, false),
    Chart(11f, FontWeight.Medium, true),;
    val style: TextStyle @Composable @ReadOnlyComposable get() = MaterialTheme.typography.of(this).copy(fontWeight = weight, fontFeatureSettings = if (digits) "tnum" else null)
}
private fun Typography.of(role: TypeRole): TextStyle = when (role) {
    TypeRole.Note -> displayLarge
    TypeRole.Reading -> displayMedium
    TypeRole.Amount -> displaySmall
    TypeRole.Title -> titleLarge
    TypeRole.Headline -> titleMedium
    TypeRole.Value -> titleMedium
    TypeRole.Body -> bodyLarge
    TypeRole.Detail -> bodyMedium
    TypeRole.Label -> labelMedium
    TypeRole.Chart -> labelSmall
}
/** Material Symbols names. */
val IconName.symbol: String get() = when (this) {
    IconName.Home -> "home"
    IconName.Sweep -> "piano"
    IconName.Tune -> "tuning_fork"
    IconName.Check -> "hearing"
    IconName.Octave -> "arrow_range"
    IconName.Client -> "assignment_ind"
    IconName.Settings -> "settings"
    IconName.Piano -> "piano"
    IconName.Previous -> "chevron_left"
    IconName.Next -> "chevron_right"
    IconName.Skip -> "skip_next"
    IconName.Mic -> "mic"
    IconName.Recording -> "graphic_eq"
    IconName.Lock -> "lock"
    IconName.Unlock -> "lock_open"
    IconName.Play -> "play_arrow"
    IconName.Stop -> "stop"
    IconName.Add -> "add"
    IconName.Share -> "share"
    IconName.More -> "more_horiz"
    IconName.Restart -> "restart_alt"
    IconName.Close -> "close"
    IconName.Down -> "expand_more"
    IconName.CheckMark -> "check"
    IconName.Warning -> "warning"
    IconName.Info -> "info"
    IconName.Methods -> "tuning_curve"
    IconName.Plan -> "checklist"
    IconName.Move -> "move_on"
    IconName.History -> "history"
    IconName.Test -> "play_circle"
    IconName.SelfCheck -> "stethoscope"
    IconName.Present -> "co_present"
    IconName.Larger -> "open_in_full"
    IconName.Smaller -> "close_fullscreen"
    IconName.Whole -> "zoom_out"
    IconName.Gift -> "redeem"
    IconName.Account -> "account_circle"
    IconName.People -> "group"
    IconName.Person -> "person"
    IconName.Calendar -> "calendar_month"
    IconName.Activity -> "assignment"
    IconName.Note -> "edit_note"
    IconName.Edit -> "edit"
    IconName.Money -> "payments"
    IconName.Invoice -> "receipt_long"
    IconName.Estimate -> "request_quote"
    IconName.Repeat -> "repeat"
    IconName.Copy -> "content_copy"
    IconName.Undo -> "undo"
    IconName.Remind -> "notifications"
    IconName.Report -> "bar_chart"
    IconName.Price -> "sell"
    IconName.Discount -> "percent"
    IconName.PayPlan -> "calendar_clock"
    IconName.Wallet -> "account_balance_wallet"
    IconName.Shop -> "storefront"
    IconName.Preview -> "visibility"
    IconName.Open -> "open_in_new"
    IconName.Camera -> "photo_camera"
    IconName.Photo -> "image"
}
