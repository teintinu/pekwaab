package com.pekwaab.app.data.model

import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.double
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Decoding of the optional `steps` array of `POST /v1/route`.
 *
 * Same configuration as `PekwaabApi.PekwaabJson`, including `coerceInputValues`, which is what makes
 * an unknown maneuver or modifier fall back to the property defaults instead of failing the route.
 */
class RouteStepParsingTest {

    private val json = Json {
        ignoreUnknownKeys = true
        coerceInputValues = true
        encodeDefaults = true
        explicitNulls = true
    }

    @Test
    fun `route response decodes turn-by-turn steps`() {
        val payload = """
            {"geometry":[{"lat":-23.55,"lon":-46.63,"timestamp_ms":0},
                         {"lat":-23.40,"lon":-46.50,"timestamp_ms":60000}],
             "distance_m":23500.0,"duration_s":1500.0,
             "steps":[
               {"instruction":"Head south","maneuver":"depart","distance_m":500.0,"duration_s":60.0},
               {"instruction":"Turn right onto Rua A","maneuver":"turn","modifier":"right",
                "road_name":"Rua A","distance_m":500.0,"duration_s":60.0},
               {"instruction":"Arrive at destination","maneuver":"arrive",
                "modifier":null,"road_name":null,"distance_m":0.0,"duration_s":0.0}]}
        """.trimIndent()

        val route = json.decodeFromString(Route.serializer(), payload)

        assertEquals(2, route.geometry.size)
        assertEquals(3, route.steps.size)
        assertEquals(ManeuverKind.DEPART, route.steps[0].maneuver)
        assertNull(route.steps[0].modifier)
        assertNull(route.steps[0].roadName)
        assertEquals(ManeuverKind.TURN, route.steps[1].maneuver)
        assertEquals(TurnModifier.RIGHT, route.steps[1].modifier)
        assertEquals("Rua A", route.steps[1].roadName)
        assertEquals(500.0, route.steps[1].distanceM, 0.0)
        assertEquals(60.0, route.steps[1].durationS, 0.0)
        assertEquals(ManeuverKind.ARRIVE, route.steps[2].maneuver)
    }

    @Test
    fun `route without steps decodes to an empty list`() {
        val payload = """{"geometry":[{"lat":1.0,"lon":2.0,"timestamp_ms":0},{"lat":1.1,"lon":2.1,"timestamp_ms":1000}],
            "distance_m":100.0,"duration_s":10.0}"""

        val route = json.decodeFromString(Route.serializer(), payload)

        assertTrue(route.steps.isEmpty())
        assertEquals(100.0, route.distanceM, 0.0)
    }

    @Test
    fun `step tolerates missing modifier road name and totals`() {
        val payload = """
            {"geometry":[{"lat":1.0,"lon":2.0,"timestamp_ms":0},{"lat":1.1,"lon":2.1,"timestamp_ms":1000}],
             "distance_m":100.0,"duration_s":10.0,
             "steps":[{"maneuver":"roundabout"},{"instruction":"go on"}]}
        """.trimIndent()

        val route = json.decodeFromString(Route.serializer(), payload)

        assertEquals(2, route.steps.size)
        assertEquals(ManeuverKind.ROUNDABOUT, route.steps[0].maneuver)
        assertNull(route.steps[0].modifier)
        assertNull(route.steps[0].roadName)
        assertEquals(0.0, route.steps[0].distanceM, 0.0)
        assertEquals("", route.steps[0].instruction)
        // No maneuver at all falls back to UNKNOWN, so the step is still usable.
        assertEquals(ManeuverKind.UNKNOWN, route.steps[1].maneuver)
        assertEquals("go on", route.steps[1].instruction)
    }

    @Test
    fun `unknown maneuver and modifier fall back to unknown and null`() {
        val payload = """
            {"geometry":[{"lat":1.0,"lon":2.0,"timestamp_ms":0},{"lat":1.1,"lon":2.1,"timestamp_ms":1000}],
             "distance_m":100.0,"duration_s":10.0,
             "steps":[{"instruction":"Take the ferry","maneuver":"ferry","modifier":"hard_left",
                       "distance_m":10.0,"duration_s":1.0}]}
        """.trimIndent()

        val route = json.decodeFromString(Route.serializer(), payload)

        assertEquals(ManeuverKind.UNKNOWN, route.steps.single().maneuver)
        assertNull(route.steps.single().modifier)
    }

    @Test
    fun `every maneuver and modifier name decodes`() {
        val maneuvers = listOf(
            "depart" to ManeuverKind.DEPART,
            "turn" to ManeuverKind.TURN,
            "continue" to ManeuverKind.CONTINUE,
            "new_name" to ManeuverKind.NEW_NAME,
            "merge" to ManeuverKind.MERGE,
            "fork" to ManeuverKind.FORK,
            "roundabout" to ManeuverKind.ROUNDABOUT,
            "ramp" to ManeuverKind.RAMP,
            "arrive" to ManeuverKind.ARRIVE,
            "unknown" to ManeuverKind.UNKNOWN,
        )
        val modifiers = listOf(
            "left" to TurnModifier.LEFT,
            "right" to TurnModifier.RIGHT,
            "slight_left" to TurnModifier.SLIGHT_LEFT,
            "slight_right" to TurnModifier.SLIGHT_RIGHT,
            "sharp_left" to TurnModifier.SHARP_LEFT,
            "sharp_right" to TurnModifier.SHARP_RIGHT,
            "straight" to TurnModifier.STRAIGHT,
            "u_turn" to TurnModifier.U_TURN,
        )

        maneuvers.forEach { (name, expected) ->
            val payload = """{"steps":[{"maneuver":"$name"}]}"""
            val route = json.decodeFromString(Route.serializer(), payload)
            assertEquals(name, expected, route.steps.single().maneuver)
        }
        modifiers.forEach { (name, expected) ->
            val payload = """{"steps":[{"maneuver":"turn","modifier":"$name"}]}"""
            val route = json.decodeFromString(Route.serializer(), payload)
            assertEquals(name, expected, route.steps.single().modifier)
        }
    }

    @Test
    fun `cached route plan keeps the steps across the round trip`() {
        val plan = RoutePlan(
            route = Route(
                geometry = listOf(
                    TripPoint(-23.55, -46.63, timestampMs = 0L),
                    TripPoint(-23.40, -46.50, timestampMs = 1_000L),
                ),
                distanceM = 23_500.0,
                durationS = 1_500.0,
                steps = listOf(
                    RouteStep(
                        instruction = "Turn right onto Rua A",
                        maneuver = ManeuverKind.TURN,
                        modifier = TurnModifier.RIGHT,
                        roadName = "Rua A",
                        distanceM = 500.0,
                        durationS = 60.0,
                    ),
                    RouteStep(
                        instruction = "Arrive at destination",
                        maneuver = ManeuverKind.ARRIVE,
                    ),
                ),
            ),
            destinationLabel = "Rua A",
            savedAtMs = 1_730_000_000_000L,
        )

        val payload = json.encodeToString(RoutePlan.serializer(), plan)
        val decoded = json.decodeFromString(RoutePlan.serializer(), payload)

        assertEquals(plan, decoded)
        assertEquals(2, decoded.route.steps.size)
        assertEquals("Rua A", decoded.route.steps.first().roadName)
        assertEquals(TurnModifier.RIGHT, decoded.route.steps.first().modifier)
        assertNull(decoded.route.steps.last().roadName)
    }

    @Test
    fun `cached plan written before steps existed still decodes`() {
        val legacy = """
            {"route":{"geometry":[{"lat":1.0,"lon":2.0,"altitude_m":null,"timestamp_ms":0},
                                  {"lat":1.1,"lon":2.1,"altitude_m":null,"timestamp_ms":1000}],
                      "distance_m":100.0,"duration_s":10.0},
             "estimate":null,"charging":null,"destination_label":"Old cache",
             "origin_lat":1.0,"origin_lon":2.0,"destination_lat":1.1,"destination_lon":2.1,
             "saved_at_ms":1730000000000}
        """.trimIndent()

        val plan = json.decodeFromString(RoutePlan.serializer(), legacy)

        assertTrue(plan.route.steps.isEmpty())
        assertEquals("Old cache", plan.destinationLabel)
        assertEquals(1.0, plan.route.geometry.first().lat, 0.0)
    }

    @Test
    fun `step json keeps snake case field names`() {
        val body = json.encodeToString(
            ListSerializer(RouteStep.serializer()),
            listOf(
                RouteStep(
                    instruction = "Turn left onto Rua B",
                    maneuver = ManeuverKind.TURN,
                    modifier = TurnModifier.SLIGHT_LEFT,
                    roadName = "Rua B",
                    distanceM = 120.0,
                    durationS = 15.0,
                ),
            ),
        )

        val step = json.parseToJsonElement(body).jsonArray.single().jsonObject
        assertEquals("turn", step["maneuver"]!!.jsonPrimitive.content)
        assertEquals("slight_left", step["modifier"]!!.jsonPrimitive.content)
        assertEquals("Rua B", step["road_name"]!!.jsonPrimitive.content)
        assertEquals(120.0, step["distance_m"]!!.jsonPrimitive.double, 0.0)
    }
}
