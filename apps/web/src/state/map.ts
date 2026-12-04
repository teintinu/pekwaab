import { atom, getDefaultStore } from "jotai";
import { MapScreenModel, type Clock, type MapIntent, type MapScreenView } from "@pekwaab/ui-domain";

const systemClock: Clock = { nowMs: () => Date.now() };

/** The screen model lives outside every component. */
export const mapModel = new MapScreenModel(systemClock);

/** Current view model, shared by every component through Jotai. */
export const mapViewAtom = atom<MapScreenView>(mapModel.update());

/** Where the vehicle is drawn on screen (filled by the map adapter). */
export const vehicleScreenAtom = atom({ x: 0, y: 0, visible: false });

/** Advance the model; the ticker drives it. */
export const tickAtom = atom(null, (_get, set) => {
  set(mapViewAtom, mapModel.update());
});

/** Apply a user intent and refresh the view model. */
export const intentAtom = atom(null, (_get, set, intent: MapIntent) => {
  mapModel.dispatch(intent);
  set(mapViewAtom, mapModel.update());
});

export const store = getDefaultStore();
