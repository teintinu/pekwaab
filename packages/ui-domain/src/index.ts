/** UI state and view models, independent of the framework. */
export { MapScreenModel, LOOK_AHEAD_METERS, SOUND_MENU_MS } from "./map/model";
export { AutoDismiss } from "./map/autoDismiss";
export { MODE_SPEED_KMH, ROUTE, ROUTE_STREETS, tripCost, type Mode } from "./map/route";
export { offsetMeters, routeLengthMeters, SimulatedVehicle, type VehicleState } from "./map/vehicle";
export type {
  ActionView,
  Clock,
  MapIntent,
  MapScreenView,
  SoundOption,
  StatView,
} from "./map/view";
