package org.opentuner.app.ui

import androidx.annotation.DrawableRes
import androidx.compose.material3.Icon
import androidx.compose.material3.LocalContentColor
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import org.opentuner.app.R
import org.opentuner.app.generated.IconName

/** Material Symbols and the design's own drawings, as `symbol` in the generated tokens names them. Only the ones in use are in the app. */
@get:DrawableRes
private val IconName.drawable: Int
    get() = when (this) {
        IconName.Sweep, IconName.Piano -> R.drawable.symbol_piano
        IconName.Tune -> R.drawable.symbol_tuning_fork
        IconName.Check -> R.drawable.symbol_hearing
        IconName.Octave -> R.drawable.symbol_arrow_range
        IconName.Client -> R.drawable.symbol_assignment_ind
        IconName.Settings -> R.drawable.symbol_settings
        IconName.Previous -> R.drawable.symbol_chevron_left
        IconName.Next -> R.drawable.symbol_chevron_right
        IconName.Mic -> R.drawable.symbol_mic
        IconName.Recording -> R.drawable.symbol_graphic_eq
        IconName.Skip -> R.drawable.symbol_skip_next
        IconName.Lock -> R.drawable.symbol_lock
        IconName.Unlock -> R.drawable.symbol_lock_open
        IconName.Play -> R.drawable.symbol_play_arrow
        IconName.Stop -> R.drawable.symbol_stop
        IconName.Add -> R.drawable.symbol_add
        IconName.Share -> R.drawable.symbol_share
        IconName.More -> R.drawable.symbol_more_horiz
        IconName.Restart -> R.drawable.symbol_restart_alt
        IconName.Close -> R.drawable.symbol_close
        IconName.Down -> R.drawable.symbol_arrow_drop_down // Android's own sign for a menu
        IconName.CheckMark -> R.drawable.symbol_check
        IconName.Warning -> R.drawable.symbol_warning
        IconName.Info -> R.drawable.symbol_info
        IconName.Methods -> R.drawable.symbol_tuning_curve
        IconName.Plan -> R.drawable.symbol_checklist
        IconName.Move -> R.drawable.symbol_move_on
        IconName.History -> R.drawable.symbol_history
        IconName.Test -> R.drawable.symbol_play_circle
        IconName.SelfCheck -> R.drawable.symbol_stethoscope
        IconName.Present -> R.drawable.symbol_co_present
        IconName.Larger -> R.drawable.symbol_open_in_full
        IconName.Smaller -> R.drawable.symbol_close_fullscreen
        IconName.Whole -> R.drawable.symbol_zoom_out
        IconName.Gift -> R.drawable.symbol_redeem
        IconName.Account -> R.drawable.symbol_account_circle
        IconName.Home -> R.drawable.symbol_home
        IconName.People -> R.drawable.symbol_group
        IconName.Person -> R.drawable.symbol_person
        IconName.Money -> R.drawable.symbol_payments
        IconName.Invoice -> R.drawable.symbol_receipt_long
        IconName.Estimate -> R.drawable.symbol_request_quote
        IconName.Repeat -> R.drawable.symbol_repeat
        IconName.Copy -> R.drawable.symbol_content_copy
        IconName.Undo -> R.drawable.symbol_undo
        IconName.Remind -> R.drawable.symbol_notifications
        IconName.Report -> R.drawable.symbol_bar_chart
        IconName.Price -> R.drawable.symbol_sell
        IconName.Discount -> R.drawable.symbol_percent
        IconName.PayPlan -> R.drawable.symbol_calendar_clock
        IconName.Wallet -> R.drawable.symbol_account_balance_wallet
        IconName.Shop -> R.drawable.symbol_storefront
        IconName.Preview -> R.drawable.symbol_visibility
        IconName.Open -> R.drawable.symbol_open_in_new
        IconName.Camera -> R.drawable.symbol_photo_camera
        IconName.Photo -> R.drawable.symbol_image
        IconName.Calendar -> R.drawable.symbol_calendar_month
        IconName.Activity -> R.drawable.symbol_assignment
        IconName.Note -> R.drawable.symbol_edit_note
        IconName.Edit -> R.drawable.symbol_edit
    }

@Composable
fun Symbol(name: IconName, modifier: Modifier = Modifier, says: String? = null, tint: Color = LocalContentColor.current) =
    Icon(painterResource(name.drawable), says, modifier, tint)
