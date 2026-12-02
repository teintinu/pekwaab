package com.pekwaab.app.i18n

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.w3c.dom.Document
import org.w3c.dom.Element
import java.io.File
import javax.xml.parsers.DocumentBuilderFactory

/**
 * Plain JVM checks over the resource XML files.
 *
 * Android resource IDs cannot resolve values in a unit test, but the files themselves can be read,
 * which is enough to catch a missing locale, a missing key, an empty translation or a placeholder
 * that a translator dropped.
 */
class LocalizationTest {

    private val baseLocale = "values"
    private val translatedLocales = listOf(
        "values-pt",
        "values-es",
        "values-fr",
        "values-de",
        "values-nl",
        "values-ru",
        "values-zh",
    )

    private val resDir: File = listOf(File("src/main/res"), File("app/src/main/res"))
        .firstOrNull { it.isDirectory }
        ?: error("Cannot locate the Android res directory from ${File(".").absolutePath}")

    @Test
    fun `every supported locale has a strings file`() {
        (listOf(baseLocale) + translatedLocales).forEach { locale ->
            val file = File(resDir, "$locale/strings.xml")
            assertTrue("Missing ${file.path}", file.isFile)
            assertTrue("Empty ${file.path}", file.length() > 0)
        }
    }

    @Test
    fun `translations cover every base string and plural without breaking placeholders`() {
        val base = parseStrings(File(resDir, "$baseLocale/strings.xml"))
        assertTrue("Base has no strings", base.strings.isNotEmpty())
        assertTrue("Base has no plurals", base.plurals.isNotEmpty())

        translatedLocales.forEach { locale ->
            val translated = parseStrings(File(resDir, "$locale/strings.xml"))
            assertEquals(
                "$locale: string names differ from the base locale",
                base.strings.keys,
                translated.strings.keys,
            )
            assertEquals(
                "$locale: plural names differ from the base locale",
                base.plurals.keys,
                translated.plurals.keys,
            )

            base.strings.forEach { (name, baseValue) ->
                val value = translated.strings.getValue(name)
                assertTrue("$locale/$name is blank", value.isNotBlank())
                assertEquals(
                    "$locale/$name changed its format placeholders",
                    placeholders(baseValue),
                    placeholders(value),
                )
            }

            base.plurals.forEach { (name, baseItems) ->
                val items = translated.plurals.getValue(name)
                assertTrue("$locale/$name has no 'other' quantity", items.containsKey("other"))
                // Languages such as Chinese only use "other", and Russian adds "few"/"many".
                if (locale != "values-zh") {
                    assertTrue(
                        "$locale/$name is missing one of ${baseItems.keys}",
                        items.keys.containsAll(baseItems.keys),
                    )
                }
                items.forEach { (quantity, value) ->
                    assertTrue("$locale/$name ($quantity) is blank", value.isNotBlank())
                    val baseValue = baseItems[quantity] ?: baseItems.getValue("other")
                    assertEquals(
                        "$locale/$name ($quantity) changed its format placeholders",
                        placeholders(baseValue),
                        placeholders(value),
                    )
                }
            }
        }
    }

    @Test
    fun `locale config lists exactly the supported languages`() {
        val config = parseXml(File(resDir, "xml/locales_config.xml"))
        val declared = config.getElementsByTagName("locale").let { nodes ->
            (0 until nodes.length).map { (nodes.item(it) as Element).getAttribute("android:name") }
        }
        assertEquals(AppLocale.supportedTags, declared)
    }

    @Test
    fun `language picker names match the supported languages`() {
        val document = parseXml(File(resDir, "$baseLocale/strings.xml"))
        val arrays = document.getElementsByTagName("string-array")
        val names = (0 until arrays.length)
            .map { arrays.item(it) as Element }
            .firstOrNull { it.getAttribute("name") == "language_names" }
        assertNotNull("language_names array is missing", names)
        val items = names!!.getElementsByTagName("item")
        assertEquals(AppLocale.supportedTags.size, items.length)
        (0 until items.length).forEach { index ->
            assertFalse("Empty language name at $index", items.item(index).textContent.isBlank())
        }
    }

    private data class StringsFile(
        val strings: Map<String, String>,
        val plurals: Map<String, Map<String, String>>,
    )

    private fun parseStrings(file: File): StringsFile {
        val document = parseXml(file)
        val strings = mutableMapOf<String, String>()
        val stringNodes = document.getElementsByTagName("string")
        for (index in 0 until stringNodes.length) {
            val element = stringNodes.item(index) as Element
            // Proper nouns (e.g. the app name) stay identical in every language.
            if (element.getAttribute("translatable") == "false") continue
            strings[element.getAttribute("name")] = element.textContent
        }
        val plurals = mutableMapOf<String, Map<String, String>>()
        val pluralNodes = document.getElementsByTagName("plurals")
        for (index in 0 until pluralNodes.length) {
            val plural = pluralNodes.item(index) as Element
            val items = plural.getElementsByTagName("item")
            plurals[plural.getAttribute("name")] = (0 until items.length).associate { itemIndex ->
                val item = items.item(itemIndex) as Element
                item.getAttribute("quantity") to item.textContent
            }
        }
        return StringsFile(strings, plurals)
    }

    private fun parseXml(file: File): Document {
        assertTrue("Missing ${file.path}", file.isFile)
        val factory = DocumentBuilderFactory.newInstance()
        factory.isNamespaceAware = false
        return factory.newDocumentBuilder().parse(file)
    }

    /** Format specifiers such as `%1$s` or `%d`; the set must survive translation unchanged. */
    private fun placeholders(value: String): Set<String> =
        PLACEHOLDER.findAll(value).map { it.value }.toSortedSet()

    private companion object {
        val PLACEHOLDER = Regex("%(?:\\d+\\$)?[a-zA-Z]")
    }
}
