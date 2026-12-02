package com.pekwaab.app.guidance

import androidx.annotation.StringRes
import com.pekwaab.app.R
import com.pekwaab.app.data.model.ManeuverKind
import com.pekwaab.app.data.model.RouteStep
import com.pekwaab.app.data.model.TurnModifier
import com.pekwaab.app.i18n.UiText

/**
 * Localized turn-by-turn copy for a [RouteStep].
 *
 * The backend sends an English `instruction`; the app never shows it. The sentence is rebuilt from
 * the provider-independent `maneuver` + `modifier` + `road_name` so every locale reads naturally,
 * and every phrase is a `strings.xml` entry (`route_step_*`, `route_modifier_*`). A step without a
 * road name drops the "onto …" part through dedicated `*_roadless` strings instead of leaving a
 * dangling preposition.
 *
 * The object is plain Kotlin: it only builds [UiText] values, so the mapping is unit tested on the
 * JVM without resolving resources.
 */
object RouteInstructions {

    /** Localized sentence of [step], e.g. "Turn right onto Rua A". */
    fun instruction(step: RouteStep): UiText {
        val road = step.roadName?.trim()?.takeIf { it.isNotEmpty() }
        val modifier = step.modifier
        return when (step.maneuver) {
            ManeuverKind.DEPART ->
                phrase(R.string.route_step_depart, R.string.route_step_depart_roadless, road)

            ManeuverKind.TURN -> when (modifier) {
                TurnModifier.U_TURN ->
                    phrase(R.string.route_step_u_turn, R.string.route_step_u_turn_roadless, road)

                // A turn without a direction, or an explicit "straight", reads as a continuation.
                null, TurnModifier.STRAIGHT ->
                    phrase(R.string.route_step_continue, R.string.route_step_continue_roadless, road)

                else -> if (road == null) {
                    UiText.Res(R.string.route_step_turn_roadless, listOf(UiText.Res(modifierRes(modifier))))
                } else {
                    UiText.Res(R.string.route_step_turn, listOf(UiText.Res(modifierRes(modifier)), road))
                }
            }

            ManeuverKind.CONTINUE ->
                phrase(R.string.route_step_continue, R.string.route_step_continue_roadless, road)

            ManeuverKind.NEW_NAME ->
                phrase(R.string.route_step_new_name, R.string.route_step_new_name_roadless, road)

            ManeuverKind.MERGE ->
                phrase(R.string.route_step_merge, R.string.route_step_merge_roadless, road)

            ManeuverKind.FORK -> if (road == null) {
                UiText.Res(R.string.route_step_fork_roadless, listOf(UiText.Res(modifierRes(modifier))))
            } else {
                UiText.Res(R.string.route_step_fork, listOf(UiText.Res(modifierRes(modifier)), road))
            }

            ManeuverKind.ROUNDABOUT ->
                phrase(R.string.route_step_roundabout, R.string.route_step_roundabout_roadless, road)

            ManeuverKind.RAMP ->
                phrase(R.string.route_step_ramp, R.string.route_step_ramp_roadless, road)

            ManeuverKind.ARRIVE -> UiText.Res(R.string.route_step_arrive)

            ManeuverKind.UNKNOWN ->
                if (road == null) {
                    UiText.Res(R.string.route_step_unknown)
                } else {
                    UiText.Res(R.string.route_step_continue, listOf(road))
                }
        }
    }

    /** "In 300 m, <instruction>"; the distance phrase is itself localized. */
    fun approaching(step: RouteStep): UiText = UiText.Res(
        R.string.route_guidance_approaching,
        listOf(UiText.Res(R.string.route_guidance_warning_distance), instruction(step)),
    )

    /** The localized sentence spoken when the destination is reached. */
    fun arrival(): UiText = UiText.Res(R.string.route_step_arrive)

    /** String id of the modifier word, e.g. "slightly left"; [TurnModifier.STRAIGHT] when absent. */
    @StringRes
    fun modifierRes(modifier: TurnModifier?): Int = when (modifier) {
        TurnModifier.LEFT -> R.string.route_modifier_left
        TurnModifier.RIGHT -> R.string.route_modifier_right
        TurnModifier.SLIGHT_LEFT -> R.string.route_modifier_slight_left
        TurnModifier.SLIGHT_RIGHT -> R.string.route_modifier_slight_right
        TurnModifier.SHARP_LEFT -> R.string.route_modifier_sharp_left
        TurnModifier.SHARP_RIGHT -> R.string.route_modifier_sharp_right
        TurnModifier.U_TURN -> R.string.route_modifier_u_turn
        TurnModifier.STRAIGHT, null -> R.string.route_modifier_straight
    }

    private fun phrase(@StringRes withRoad: Int, @StringRes roadless: Int, road: String?): UiText =
        if (road == null) UiText.Res(roadless) else UiText.Res(withRoad, listOf(road))
}
