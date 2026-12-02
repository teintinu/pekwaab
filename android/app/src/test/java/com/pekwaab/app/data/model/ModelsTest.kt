package com.pekwaab.app.data.model

import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.double
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.long
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ModelsTest {

    /** Same configuration as `PekwaabApi.PekwaabJson`. */
    private val json = Json {
        ignoreUnknownKeys = true
        coerceInputValues = true
        encodeDefaults = true
        explicitNulls = true
    }

    @Test
    fun `route response decodes geometry and totals`() {
        val payload = """
            {"geometry":[
              {"lat":-23.55,"lon":-46.63,"altitude_m":null,"timestamp_ms":0},
              {"lat":-23.40,"lon":-46.50,"altitude_m":760.0,"timestamp_ms":60000}
            ],"distance_m":23500.0,"duration_s":1500.0}
        """.trimIndent()

        val route = json.decodeFromString(Route.serializer(), payload)

        assertEquals(2, route.geometry.size)
        assertNull(route.geometry.first().altitudeM)
        assertEquals(760.0, route.geometry.last().altitudeM!!, 0.0)
        assertEquals(23_500.0, route.distanceM, 0.0)
        assertEquals(1_500.0, route.durationS, 0.0)
    }

    @Test
    fun `route request serializes snake case waypoints`() {
        val body = json.encodeToString(
            RouteRequest.serializer(),
            RouteRequest(
                listOf(
                    RouteWaypoint(lat = -23.55, lon = -46.63),
                    RouteWaypoint(lat = -23.40, lon = -46.50, timestampMs = 1_000L),
                ),
            ),
        )

        val waypoints = json.parseToJsonElement(body).jsonObject["waypoints"]!!.jsonArray
        assertEquals(2, waypoints.size)
        val first = waypoints[0].jsonObject
        assertEquals(-23.55, first["lat"]!!.jsonPrimitive.double, 0.0)
        assertEquals(-46.63, first["lon"]!!.jsonPrimitive.double, 0.0)
        assertEquals(0L, first["timestamp_ms"]!!.jsonPrimitive.long)
        assertEquals(1_000L, waypoints[1].jsonObject["timestamp_ms"]!!.jsonPrimitive.long)
    }

    @Test
    fun `place response decodes optional address and kind`() {
        val payload = """
            [{"id":"p1","name":"Posto Ipiranga","kind":"fuel","lat":-23.5614,"lon":-46.6559,
              "address":null},
             {"id":"p2","name":"Praça da Sé","kind":"attraction","lat":-23.5505,"lon":-46.6333,
              "address":"Sé, São Paulo"}]
        """.trimIndent()

        val places = json.decodeFromString(ListSerializer(Place.serializer()), payload)

        assertEquals(PlaceKind.FUEL, places[0].kind)
        assertNull(places[0].address)
        assertEquals("Fuel", places[0].kind.displayName())
        assertEquals("Sé, São Paulo", places[1].address)
        assertEquals(PlaceKind.ATTRACTION, places[1].kind)
    }

    @Test
    fun `unknown place kind falls back to other`() {
        val payload = """{"id":"p9","name":"Space port","kind":"spaceship","lat":1.0,"lon":2.0}"""

        val place = json.decodeFromString(Place.serializer(), payload)

        assertEquals(PlaceKind.OTHER, place.kind)
    }

    @Test
    fun `traffic response decodes delay severity and optional values`() {
        val payload = """
            [{"id":"t-sp-1","kind":"jam","lat":-23.5614,"lon":-46.6559,"severity":2,
              "delay_s":360,"reported_at_ms":1730000000000,"expires_at_ms":1730000900000,
              "source":"static-demo"},
             {"id":"t-sp-2","kind":"road_closure","lat":-23.56,"lon":-46.65,"severity":3,
              "delay_s":null,"reported_at_ms":1730000000000,"expires_at_ms":1730000900000,
              "source":"static-demo"}]
        """.trimIndent()

        val incidents = json.decodeFromString(ListSerializer(TrafficIncident.serializer()), payload)

        assertEquals(TrafficKind.JAM, incidents[0].kind)
        assertEquals(2, incidents[0].severity)
        assertEquals(360L, incidents[0].delayS)
        assertEquals("Traffic jam", incidents[0].kind.displayName())
        assertNull(incidents[1].delayS)
        assertEquals(TrafficKind.ROAD_CLOSURE, incidents[1].kind)
        assertEquals("static-demo", incidents[1].source)
    }

    @Test
    fun `unknown traffic kind falls back to hazard`() {
        val payload = """
            {"id":"t1","kind":"police","lat":0.0,"lon":0.0,"severity":1,"delay_s":null,
             "reported_at_ms":0,"expires_at_ms":1,"source":"demo"}
        """.trimIndent()

        val incident = json.decodeFromString(TrafficIncident.serializer(), payload)

        assertEquals(TrafficKind.HAZARD, incident.kind)
    }

    @Test
    fun `charging plan decodes nested station and stop fields`() {
        val payload = """
            {"stops":[{"station":{"id":"s1","name":"Posto Elétrico","lat":-23.5,"lon":-46.6,
               "power_kw":150.0,"connectors":["ccs2","type2"],"price_per_kwh":0.6,
               "available":2,"total":4},
              "at_distance_m":12345.0,"arrival_soc_percent":18.5,
              "departure_soc_percent":80.0,"charge_minutes":24.0}],
             "total_charge_minutes":24.0,"total_distance_m":300000.0,"feasible":true}
        """.trimIndent()

        val plan = json.decodeFromString(ChargingPlan.serializer(), payload)

        assertTrue(plan.feasible)
        assertEquals(1, plan.stops.size)
        val stop = plan.stops.first()
        assertEquals("Posto Elétrico", stop.station.name)
        assertEquals(150.0, stop.station.powerKw, 0.0)
        assertEquals(listOf(ConnectorType.CCS2, ConnectorType.TYPE2), stop.station.connectors)
        assertEquals(12_345.0, stop.atDistanceM, 0.0)
        assertEquals(18.5, stop.arrivalSocPercent, 0.0)
        assertEquals(80.0, stop.departureSocPercent, 0.0)
        assertEquals(24.0, stop.chargeMinutes, 0.0)
    }

    @Test
    fun `charging plan request always sends numeric soc and reserve`() {
        val body = json.encodeToString(
            ChargingPlanRequest.serializer(),
            ChargingPlanRequest(
                points = listOf(TripPoint(-23.55, -46.63, altitudeM = 760.0, timestampMs = 0L)),
                startSocPercent = 72.0,
            ),
        )

        val root = json.parseToJsonElement(body).jsonObject
        assertEquals(1, root["points"]!!.jsonArray.size)
        assertEquals(72.0, root["start_soc_percent"]!!.jsonPrimitive.double, 0.0)
        assertEquals(10.0, root["reserve_percent"]!!.jsonPrimitive.double, 0.0)
    }

    @Test
    fun `trip estimate decodes soc after and nullable fuel`() {
        val payload = """
            {"distance_m":12345.6,"duration_s":900,"average_speed_kmh":49.4,"energy_wh":2100.0,
             "fuel_liters":null,"breakdown":{"rolling_wh":800,"aero_wh":700,"grade_wh":300,
             "aux_wh":300},"altitude_gain_m":120.0,"soc_after_percent":68.5,
             "trip":{"distance_m":12345.6}}
        """.trimIndent()

        val estimate = json.decodeFromString(TripEstimate.serializer(), payload)

        assertEquals(2_100.0, estimate.energyWh, 0.0)
        assertNull(estimate.fuelLiters)
        assertEquals(68.5, estimate.socAfterPercent!!, 0.0)
        assertEquals(800.0, estimate.breakdown.rollingWh, 0.0)
    }

    @Test
    fun `route plan round trips through the cached payload`() {
        val plan = RoutePlan(
            route = Route(
                geometry = listOf(
                    TripPoint(-23.55, -46.63, altitudeM = 760.0, timestampMs = 0L),
                    TripPoint(-23.40, -46.50, altitudeM = null, timestampMs = 1_000L),
                ),
                distanceM = 23_500.0,
                durationS = 1_500.0,
            ),
            estimate = TripEstimate(energyWh = 2_100.0, socAfterPercent = 68.5),
            charging = ChargingPlan(
                stops = listOf(
                    ChargingStop(
                        station = ChargingStation(id = "s1", name = "Posto", powerKw = 150.0),
                        atDistanceM = 12_000.0,
                        arrivalSocPercent = 20.0,
                        departureSocPercent = 80.0,
                        chargeMinutes = 24.0,
                    ),
                ),
                totalChargeMinutes = 24.0,
                totalDistanceM = 23_500.0,
                feasible = true,
            ),
            destinationLabel = "Posto Ipiranga",
            originLat = -23.55,
            originLon = -46.63,
            destinationLat = -23.40,
            destinationLon = -46.50,
            savedAtMs = 1_730_000_000_000L,
        )

        val payload = json.encodeToString(RoutePlan.serializer(), plan)
        val decoded = json.decodeFromString(RoutePlan.serializer(), payload)

        assertEquals(plan, decoded)
        assertEquals(1, decoded.chargingStopCount)
        assertFalse(decoded.route.geometry.isEmpty())
        assertEquals(23_500.0, decoded.route.distanceM, 0.0)
    }
}
