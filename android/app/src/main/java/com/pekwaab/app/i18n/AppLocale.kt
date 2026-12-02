package com.pekwaab.app.i18n

import android.app.Activity
import android.app.LocaleManager
import android.content.Context
import android.content.ContextWrapper
import android.content.res.Configuration
import android.os.Build
import android.os.LocaleList
import java.util.Locale

/**
 * App-wide language selection.
 *
 * On Android 13+ the platform [LocaleManager] stores and applies the choice; on older releases the
 * activity base context is wrapped with the selected locale. The choice is also mirrored in shared
 * preferences so a wrapped context can be built before the platform has applied anything and so
 * "system default" survives a process restart on every API level.
 */
object AppLocale {
    const val SYSTEM_DEFAULT = ""

    /** Language tags in the same order as `R.array.language_names` and `locales_config.xml`. */
    val supportedTags: List<String> = listOf("en", "pt", "es", "fr", "de", "nl", "ru", "zh")

    private const val PREFS_NAME = "pekwaab_locale"
    private const val KEY_TAG = "app_language"

    /**
     * The active app language tag, or [SYSTEM_DEFAULT] when the app follows the system language.
     *
     * From Android 13 on the platform owns the choice (it can also be changed in the system's
     * per-app language settings), so [LocaleManager] is the source of truth there.
     */
    fun savedTag(context: Context): String {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            val tags = context.getSystemService(LocaleManager::class.java)
                .applicationLocales
                .toLanguageTags()
            val language = Locale.forLanguageTag(tags.substringBefore(',')).language
            return if (language in supportedTags) language else SYSTEM_DEFAULT
        }
        return context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
            .getString(KEY_TAG, SYSTEM_DEFAULT)
            .orEmpty()
            .takeIf { it in supportedTags }
            ?: SYSTEM_DEFAULT
    }

    /**
     * Persists [tag] and applies it. The hosting activity recreates itself on API levels below 33;
     * from 33 on the platform recreates it after [LocaleManager] changes the app locale.
     */
    fun set(context: Context, tag: String) {
        val normalized = tag.takeIf { it in supportedTags } ?: SYSTEM_DEFAULT
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
            .edit()
            .putString(KEY_TAG, normalized)
            .apply()
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            val manager = context.getSystemService(LocaleManager::class.java)
            manager.applicationLocales =
                if (normalized.isEmpty()) {
                    LocaleList.getEmptyLocaleList()
                } else {
                    LocaleList.forLanguageTags(normalized)
                }
        } else {
            context.findActivity()?.recreate()
        }
    }

    private fun Context.findActivity(): Activity? {
        var current: Context = this
        while (current is ContextWrapper) {
            if (current is Activity) return current
            current = current.baseContext
        }
        return null
    }

    /** Wraps [base] with the selected locale for a component that is not managed by the platform. */
    fun wrap(base: Context): Context {
        val tag = savedTag(base)
        if (tag.isEmpty()) return base
        val locale = Locale.forLanguageTag(tag)
        val configuration = Configuration(base.resources.configuration)
        configuration.setLocale(locale)
        return base.createConfigurationContext(configuration)
    }
}
