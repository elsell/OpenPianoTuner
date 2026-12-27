package org.openpianotuner.app

import android.content.Intent
import android.net.Uri
import uniffi.openpianotuner.Contact

/** Opens the phone, messages, mail or a map with this filled in. The person decides there whether anything goes out. */
fun Contact.intent(): Intent = when (this) {
    is Contact.Call -> Intent(Intent.ACTION_DIAL, Uri.fromParts("tel", number(to), null))
    is Contact.Text -> Intent(Intent.ACTION_SENDTO, Uri.fromParts("smsto", number(to), null)).putExtra("sms_body", text)
    is Contact.Email -> Intent(Intent.ACTION_SENDTO, Uri.parse("mailto:" + Uri.encode(to, "@") + filled("subject" to subject, "body" to text)))
    is Contact.Web -> Intent(Intent.ACTION_VIEW, Uri.parse(to))
    is Contact.Map -> Intent(Intent.ACTION_VIEW, Uri.parse("geo:0,0?q=" + Uri.encode(to)))
}

private fun number(typed: String) = typed.filter { it in '0'..'9' || it in "+*#,;" }
private fun filled(vararg parts: Pair<String, String>) = parts.filter { it.second.isNotEmpty() }.joinToString("&", "?") { (name, value) -> name + "=" + Uri.encode(value) }
