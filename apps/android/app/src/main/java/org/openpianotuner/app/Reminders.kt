package org.openpianotuner.app

import android.Manifest
import android.app.AlarmManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import androidx.core.content.ContextCompat
import org.json.JSONArray
import org.json.JSONObject
import uniffi.openpianotuner.Reminder

private const val KEPT = "reminders"
private const val CHANNEL = "due"

/** Shows the core's reminders at their times, also when the app is closed. Android forgets alarms when it restarts, so they are kept here too. */
object Reminders {
    fun allowed(context: Context) = Build.VERSION.SDK_INT < 33 || ContextCompat.checkSelfPermission(context, Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED

    /** These and no others. */
    fun set(context: Context, all: List<Reminder>) {
        keep(context, all)
        wakeForNext(context)
    }

    private fun store(context: Context) = context.getSharedPreferences(KEPT, Context.MODE_PRIVATE)
    private fun keep(context: Context, all: List<Reminder>) =
        store(context).edit().putString(KEPT, JSONArray(all.map { JSONObject().put("at", it.at).put("title", it.title).put("text", it.text).put("opens", it.opens) }).toString()).apply()
    private fun kept(context: Context): List<Reminder> {
        val all = JSONArray(store(context).getString(KEPT, null) ?: return emptyList())
        return List(all.length()) { all.getJSONObject(it).run { Reminder(getDouble("at"), getString("title"), getString("text"), optString("opens", "due")) } }
    }

    /** Android is only asked for the first one that is still to come. That one asks for the next. */
    fun wakeForNext(context: Context) {
        val alarms = context.getSystemService(AlarmManager::class.java)
        val alarm = PendingIntent.getBroadcast(context, 0, Intent(context, ReminderReceiver::class.java), PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        val next = kept(context).minOfOrNull { it.at }
        // A few minutes early or late make no difference, so it needs no exact alarm.
        if (next == null) alarms.cancel(alarm) else alarms.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, next.toLong(), alarm)
    }

    /** Shows those whose time has come, and lets go of them. One that is days late, because the device was off, still counts. */
    fun showDue(context: Context) {
        val (now, later) = kept(context).partition { it.at <= System.currentTimeMillis() }
        if (now.isEmpty()) return
        keep(context, later)
        if (!allowed(context)) return
        val shower = context.getSystemService(NotificationManager::class.java)
        for (reminder in now.takeLast(3)) {
            shower.createNotificationChannel(NotificationChannel(CHANNEL, reminder.title, NotificationManager.IMPORTANCE_DEFAULT))
            val open = Intent(context, MainActivity::class.java).putExtra(MainActivity.OPENS, reminder.opens).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP)
            val note = Notification.Builder(context, CHANNEL)
                .setSmallIcon(R.drawable.symbol_calendar_month)
                .setContentTitle(reminder.title)
                .setContentText(reminder.text)
                .setStyle(Notification.BigTextStyle().bigText(reminder.text))
                .setAutoCancel(true)
                .setContentIntent(PendingIntent.getActivity(context, reminder.opens.hashCode(), open, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT))
                .build()
            shower.notify((reminder.at / 60_000).toInt() * 31 + reminder.opens.hashCode(), note)
        }
    }
}

/** Woken by an alarm, and after the device or the app was started anew. */
class ReminderReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        Reminders.showDue(context)
        Reminders.wakeForNext(context)
    }
}
