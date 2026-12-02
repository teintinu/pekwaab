package com.pekwaab.app.util

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import androidx.core.content.ContextCompat

fun Context.hasPermission(permission: String): Boolean =
    ContextCompat.checkSelfPermission(this, permission) == PackageManager.PERMISSION_GRANTED

fun Context.hasLocationPermission(): Boolean =
    hasPermission(Manifest.permission.ACCESS_FINE_LOCATION) ||
        hasPermission(Manifest.permission.ACCESS_COARSE_LOCATION)

fun Context.hasAudioPermission(): Boolean = hasPermission(Manifest.permission.RECORD_AUDIO)

/**
 * Runtime permissions needed by the OBD-II screen.
 *
 * Android 12 split Bluetooth into `BLUETOOTH_SCAN`/`BLUETOOTH_CONNECT`; below 12 both are install
 * time permissions and a BLE scan instead requires location.
 */
fun obd2RuntimePermissions(): Array<String> =
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
        arrayOf(Manifest.permission.BLUETOOTH_SCAN, Manifest.permission.BLUETOOTH_CONNECT)
    } else {
        arrayOf(Manifest.permission.ACCESS_FINE_LOCATION)
    }

fun Context.hasObd2Permissions(): Boolean =
    hasObd2ScanPermission() && hasObd2ConnectPermission()

fun Context.hasObd2ScanPermission(): Boolean =
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
        hasPermission(Manifest.permission.BLUETOOTH_SCAN)
    } else {
        hasLocationPermission()
    }

fun Context.hasObd2ConnectPermission(): Boolean =
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
        hasPermission(Manifest.permission.BLUETOOTH_CONNECT)
    } else {
        // BLUETOOTH/BLUETOOTH_ADMIN are install-time permissions before Android 12.
        true
    }
