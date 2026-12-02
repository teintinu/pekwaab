package com.pekwaab.app.data.obd2

import kotlinx.coroutines.flow.Flow

/** State of the Bluetooth link to the OBD-II adapter. */
sealed interface LinkState {
    /** No connection has been attempted yet. */
    data object Idle : LinkState

    /** Looking for nearby adapters. */
    data object Scanning : LinkState

    /** A GATT connection is being established. */
    data class Connecting(val adapterName: String? = null) : LinkState

    /** The adapter is connected and its FFE1/FFF1 characteristic is ready. */
    data class Connected(val adapterName: String? = null, val address: String? = null) : LinkState

    /** The link was closed, either by the user or by the adapter. */
    data object Disconnected : LinkState

    /** Bluetooth is unavailable or the connection failed. */
    data class Error(val message: String) : LinkState
}

/**
 * Failure talking to the adapter: missing permission, Bluetooth off, a timed-out command or an
 * adapter that does not expose the expected service.
 */
class Obd2Exception(message: String, cause: Throwable? = null) : Exception(message, cause)

/**
 * Text link to an ELM327-class adapter.
 *
 * Implementations only move commands and responses. The ELM327 protocol itself (echo,
 * `SEARCHING...`, prompts, `NO DATA`, `?`) is handled by [Elm327Client], so it can be tested with a
 * fake transport without Bluetooth.
 */
interface Obd2Transport {
    /** Link state, updated by the implementation and observed by the UI. */
    val state: Flow<LinkState>

    /** Scans for (when needed), connects to and initializes the adapter. */
    suspend fun connect()

    /** Closes the link. Safe to call when already disconnected. */
    suspend fun disconnect()

    /** Sends one command and returns the raw adapter response, prompt included. */
    suspend fun command(text: String): String
}
