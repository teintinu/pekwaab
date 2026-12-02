package com.pekwaab.app.guidance

import com.pekwaab.app.R
import com.pekwaab.app.data.model.ManeuverKind
import com.pekwaab.app.data.model.RouteStep
import com.pekwaab.app.data.model.TurnModifier
import com.pekwaab.app.i18n.UiText
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Test

/**
 * The step-to-copy mapping is pure Kotlin: it returns [UiText] values (resource id plus arguments),
 * so the mapping can be asserted without resolving Android resources.
 */
class RouteInstructionsTest {

    private fun step(
        maneuver: ManeuverKind,
        modifier: TurnModifier? = null,
        roadName: String? = null,
    ) = RouteStep(maneuver = maneuver, modifier = modifier, roadName = roadName, distanceM = 100.0)

    @Test
    fun `turn uses the localized modifier and the road name`() {
        assertEquals(
            UiText.Res(
                R.string.route_step_turn,
                listOf(UiText.Res(R.string.route_modifier_slight_right), "Rua A"),
            ),
            RouteInstructions.instruction(
                step(ManeuverKind.TURN, TurnModifier.SLIGHT_RIGHT, "Rua A"),
            ),
        )
    }

    @Test
    fun `turn without a road name drops the onto part`() {
        assertEquals(
            UiText.Res(
                R.string.route_step_turn_roadless,
                listOf(UiText.Res(R.string.route_modifier_left)),
            ),
            RouteInstructions.instruction(step(ManeuverKind.TURN, TurnModifier.LEFT)),
        )
    }

    @Test
    fun `turn without a direction reads as a continuation`() {
        assertEquals(
            UiText.Res(R.string.route_step_continue, listOf("Rua A")),
            RouteInstructions.instruction(step(ManeuverKind.TURN, null, "Rua A")),
        )
        assertEquals(
            UiText.Res(R.string.route_step_continue, listOf("Rua A")),
            RouteInstructions.instruction(step(ManeuverKind.TURN, TurnModifier.STRAIGHT, "Rua A")),
        )
    }

    @Test
    fun `u-turn and roundabout have their own phrases`() {
        assertEquals(
            UiText.Res(R.string.route_step_u_turn, listOf("Rua A")),
            RouteInstructions.instruction(step(ManeuverKind.TURN, TurnModifier.U_TURN, "Rua A")),
        )
        assertEquals(
            UiText.Res(R.string.route_step_u_turn_roadless),
            RouteInstructions.instruction(step(ManeuverKind.TURN, TurnModifier.U_TURN)),
        )
        assertEquals(
            UiText.Res(R.string.route_step_roundabout_roadless),
            RouteInstructions.instruction(step(ManeuverKind.ROUNDABOUT)),
        )
    }

    @Test
    fun `fork keeps the modifier and merge ignores it`() {
        assertEquals(
            UiText.Res(
                R.string.route_step_fork,
                listOf(UiText.Res(R.string.route_modifier_right), "Rua A"),
            ),
            RouteInstructions.instruction(step(ManeuverKind.FORK, TurnModifier.RIGHT, "Rua A")),
        )
        assertEquals(
            UiText.Res(
                R.string.route_step_fork_roadless,
                listOf(UiText.Res(R.string.route_modifier_straight)),
            ),
            RouteInstructions.instruction(step(ManeuverKind.FORK)),
        )
        assertEquals(
            UiText.Res(R.string.route_step_merge, listOf("Rua A")),
            RouteInstructions.instruction(step(ManeuverKind.MERGE, TurnModifier.LEFT, "Rua A")),
        )
    }

    @Test
    fun `depart continue new name and ramp use the road name when present`() {
        listOf(
            ManeuverKind.DEPART to R.string.route_step_depart,
            ManeuverKind.CONTINUE to R.string.route_step_continue,
            ManeuverKind.NEW_NAME to R.string.route_step_new_name,
            ManeuverKind.RAMP to R.string.route_step_ramp,
        ).forEach { (maneuver, expected) ->
            assertEquals(
                maneuver.name,
                UiText.Res(expected, listOf("Rua A")),
                RouteInstructions.instruction(step(maneuver, roadName = "Rua A")),
            )
        }
    }

    @Test
    fun `arrival and unknown steps still produce a sentence`() {
        assertEquals(UiText.Res(R.string.route_step_arrive), RouteInstructions.instruction(step(ManeuverKind.ARRIVE)))
        assertEquals(
            UiText.Res(R.string.route_step_unknown),
            RouteInstructions.instruction(step(ManeuverKind.UNKNOWN)),
        )
        assertEquals(
            UiText.Res(R.string.route_step_continue, listOf("Rua A")),
            RouteInstructions.instruction(step(ManeuverKind.UNKNOWN, roadName = "Rua A")),
        )
    }

    @Test
    fun `blank road names are treated as missing`() {
        assertEquals(
            UiText.Res(R.string.route_step_continue_roadless),
            RouteInstructions.instruction(step(ManeuverKind.CONTINUE, roadName = "   ")),
        )
    }

    @Test
    fun `approaching embeds the localized warning distance and the instruction`() {
        val instruction = RouteInstructions.instruction(
            step(ManeuverKind.TURN, TurnModifier.RIGHT, "Rua A"),
        )

        assertEquals(
            UiText.Res(
                R.string.route_guidance_approaching,
                listOf(UiText.Res(R.string.route_guidance_warning_distance), instruction),
            ),
            RouteInstructions.approaching(step(ManeuverKind.TURN, TurnModifier.RIGHT, "Rua A")),
        )
        assertEquals(UiText.Res(R.string.route_step_arrive), RouteInstructions.arrival())
    }

    @Test
    fun `every turn modifier maps to a distinct resource`() {
        val ids = TurnModifier.entries.map { RouteInstructions.modifierRes(it) }

        assertEquals(TurnModifier.entries.size, ids.toSet().size)
        ids.forEach { id -> assertNotEquals(0, id) }
        // A missing modifier is spoken as "straight", used by forks with no direction.
        assertEquals(R.string.route_modifier_straight, RouteInstructions.modifierRes(null))
    }
}
