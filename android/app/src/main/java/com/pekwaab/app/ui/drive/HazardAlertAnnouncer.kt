package com.pekwaab.app.ui.drive

import android.content.Context
import com.pekwaab.app.R
import com.pekwaab.app.data.model.HazardAlert
import com.pekwaab.app.guidance.GuidanceSpeaker
import com.pekwaab.app.i18n.AppLocale
import com.pekwaab.app.ui.formatDistance
import com.pekwaab.app.ui.labelRes

/**
 * Speaks proximity alerts with an app-scoped [GuidanceSpeaker].
 *
 * It lives outside the Drive screen so a hazard is still announced while the driver is on another
 * tab of the same tracking session. The engine is created lazily on the first announcement and
 * rebuilt when the in-app language changes, so the utterance follows the app locale. Every engine
 * failure stays inside [GuidanceSpeaker]: this class never throws and never reports to the UI.
 */
class HazardAlertAnnouncer(context: Context) {
    private val appContext = context.applicationContext
    private var localeTag: String? = null
    private var speaker: GuidanceSpeaker? = null

    /** Speaks [alert]; must be called from the main thread. */
    fun announce(alert: HazardAlert) {
        val localized = AppLocale.wrap(appContext)
        val tag = localized.resources.configuration.locales[0].toLanguageTag()
        val engine = speakerFor(tag)
        val kind = localized.getString(alert.kind.labelRes())
        val distance = localized.resources.formatDistance(alert.distanceM)
        engine.speak(localized.getString(R.string.drive_hazard_alert_announcement, kind, distance))
    }

    /** Stops the current utterance, e.g. when the driver mutes announcements or tracking ends. */
    fun stop() {
        speaker?.stop()
    }

    private fun speakerFor(tag: String): GuidanceSpeaker {
        val current = speaker
        if (current != null && tag == localeTag) return current
        current?.destroy()
        val created = GuidanceSpeaker(AppLocale.wrap(appContext))
        created.start()
        speaker = created
        localeTag = tag
        return created
    }
}
