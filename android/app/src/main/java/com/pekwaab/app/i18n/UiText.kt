package com.pekwaab.app.i18n

import android.content.Context
import android.content.res.Resources
import androidx.annotation.PluralsRes
import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource

/**
 * A user-visible text that is resolved against the current app locale when it is drawn or spoken.
 *
 * ViewModels and repositories keep [UiText] values instead of formatted strings, so a language
 * change always shows the new locale even for a state that was produced earlier.
 */
sealed interface UiText {

    /** A string resource with optional format arguments; arguments may themselves be [UiText]. */
    data class Res(@StringRes val id: Int, val args: List<Any> = emptyList()) : UiText

    /** A plural resource; [args] must include the count as its first argument when it is shown. */
    data class Plural(@PluralsRes val id: Int, val count: Int, val args: List<Any> = emptyList()) : UiText

    /** Already-formatted text, e.g. a diagnostic message from the network or a Bluetooth stack. */
    data class Raw(val value: String) : UiText

    /** Several texts joined with [separator]; used for spoken status summaries. */
    data class Join(val parts: List<UiText>, val separator: String = ", ") : UiText

    companion object {
        fun res(@StringRes id: Int, vararg args: Any): UiText = Res(id, args.toList())

        fun plural(@PluralsRes id: Int, count: Int, vararg args: Any): UiText = Plural(id, count, args.toList())
    }
}

/** Resolves [text] for a non-Compose caller such as the Android Auto screen. */
fun Resources.resolve(text: UiText): String = when (text) {
    is UiText.Res -> getString(text.id, *text.args.map(::resolveArg).toTypedArray())
    is UiText.Plural -> getQuantityString(text.id, text.count, *text.args.map(::resolveArg).toTypedArray())
    is UiText.Raw -> text.value
    is UiText.Join -> text.parts.joinToString(text.separator) { resolve(it) }
}

private fun Resources.resolveArg(arg: Any): Any = if (arg is UiText) resolve(arg) else arg

fun Context.resolve(text: UiText): String = resources.resolve(text)

/** Resolves [text] in a composable, re-reading the resources when the locale changes. */
@Composable
fun UiText.asString(): String = when (this) {
    is UiText.Res -> {
        val resolved = ArrayList<Any>(args.size)
        for (arg in args) resolved += if (arg is UiText) arg.asString() else arg
        stringResource(id, *resolved.toTypedArray())
    }

    is UiText.Plural -> {
        val resolved = ArrayList<Any>(args.size)
        for (arg in args) resolved += if (arg is UiText) arg.asString() else arg
        pluralStringResource(id, count, *resolved.toTypedArray())
    }

    is UiText.Raw -> value

    is UiText.Join -> {
        val resolved = ArrayList<String>(parts.size)
        for (part in parts) resolved += part.asString()
        resolved.joinToString(separator)
    }
}
