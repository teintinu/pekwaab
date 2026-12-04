/** M1 fixture route and trip economics. Pure data and math, no DOM. */
export type Mode = "drive" | "walk";

export const MODE_SPEED_KMH: Record<Mode, number> = { drive: 52, walk: 5 };
export const ROUTE: [number, number][] = [
  [13.405, 52.52],
  [13.409, 52.5215],
  [13.4135, 52.523],
  [13.418, 52.5245],
  [13.4225, 52.526],
  [13.4185, 52.5275],
  [13.414, 52.5265],
  [13.4095, 52.525],
  [13.405, 52.52],
];
export const ROUTE_STREETS = [
  "Alte Jakobstraße",
  "Rungestraße",
  "Axel-Springer-Straße",
  "Grunerstraße",
  "Alexanderstraße",
  "Rathausstraße",
  "Spandauer Straße",
  "Gertraudenstraße",
  "Alte Jakobstraße",
];
export const FUEL_CONSUMPTION_L_PER_100KM = 7.5;
export const FUEL_PRICE_PER_L = 1.75;

export function tripCost(distanceKm: number): number {
  return (distanceKm * FUEL_CONSUMPTION_L_PER_100KM * FUEL_PRICE_PER_L) / 100;
}
