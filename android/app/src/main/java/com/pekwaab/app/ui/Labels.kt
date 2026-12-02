package com.pekwaab.app.ui

import androidx.annotation.StringRes
import com.pekwaab.app.R
import com.pekwaab.app.data.model.HazardKind
import com.pekwaab.app.data.model.PlaceKind
import com.pekwaab.app.data.model.TrafficKind
import com.pekwaab.app.data.model.VehicleKind

/** Display labels for the enums that cross the API/UI boundary. */

@StringRes
fun VehicleKind.labelRes(): Int = when (this) {
    VehicleKind.ELECTRIC -> R.string.vehicle_kind_electric
    VehicleKind.COMBUSTION -> R.string.vehicle_kind_combustion
    VehicleKind.HYBRID -> R.string.vehicle_kind_hybrid
}

@StringRes
fun HazardKind.labelRes(): Int = when (this) {
    HazardKind.ACCIDENT -> R.string.hazard_kind_accident
    HazardKind.HAZARD -> R.string.hazard_kind_hazard
    HazardKind.POTHOLE -> R.string.hazard_kind_pothole
    HazardKind.ROAD_CLOSURE -> R.string.hazard_kind_road_closure
    HazardKind.CONSTRUCTION -> R.string.hazard_kind_construction
    HazardKind.STOPPED_VEHICLE -> R.string.hazard_kind_stopped_vehicle
    HazardKind.FLOODING -> R.string.hazard_kind_flooding
    HazardKind.DEBRIS -> R.string.hazard_kind_debris
    HazardKind.ANIMAL -> R.string.hazard_kind_animal
}

@StringRes
fun PlaceKind.labelRes(): Int = when (this) {
    PlaceKind.FUEL -> R.string.place_kind_fuel
    PlaceKind.CHARGING -> R.string.place_kind_charging
    PlaceKind.FOOD -> R.string.place_kind_food
    PlaceKind.PARKING -> R.string.place_kind_parking
    PlaceKind.LODGING -> R.string.place_kind_lodging
    PlaceKind.SHOP -> R.string.place_kind_shop
    PlaceKind.ATTRACTION -> R.string.place_kind_attraction
    PlaceKind.OTHER -> R.string.place_kind_other
}

@StringRes
fun TrafficKind.labelRes(): Int = when (this) {
    TrafficKind.JAM -> R.string.traffic_kind_jam
    TrafficKind.ACCIDENT -> R.string.traffic_kind_accident
    TrafficKind.CONSTRUCTION -> R.string.traffic_kind_construction
    TrafficKind.ROAD_CLOSURE -> R.string.traffic_kind_road_closure
    TrafficKind.HAZARD -> R.string.traffic_kind_hazard
    TrafficKind.WEATHER -> R.string.traffic_kind_weather
}
