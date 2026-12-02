package com.pekwaab.app.data.repo

import com.pekwaab.app.data.api.PekwaabApi
import com.pekwaab.app.data.model.Place
import com.pekwaab.app.util.BoundingBox

/**
 * Place search (`GET /v1/search`).
 *
 * The query bound (2–120 characters) and the result limit (1–20) come from the domain; the screen
 * debounces keystrokes and calls this repository, which never touches the UI.
 */
class PlacesRepository(
    private val api: PekwaabApi,
) {
    /** Returns an empty list for a query the backend would reject instead of throwing. */
    suspend fun search(query: String, box: BoundingBox? = null, limit: Int = DEFAULT_LIMIT): List<Place> {
        val trimmed = query.trim()
        if (trimmed.length < MIN_QUERY_CHARS || trimmed.length > MAX_QUERY_CHARS) return emptyList()
        return api.searchPlaces(trimmed, box, limit.coerceIn(1, MAX_RESULTS))
    }

    companion object {
        const val MIN_QUERY_CHARS = 2
        const val MAX_QUERY_CHARS = 120
        const val MAX_RESULTS = 20
        const val DEFAULT_LIMIT = 10
    }
}
