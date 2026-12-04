import { MODE_SPEED_KMH, ROUTE, type Mode } from "./scenario";

export interface VehicleState {
  lng: number;
  lat: number;
  headingDeg: number;
  speedKmh: number;
}

const EARTH_RADIUS_M = 6_371_000;

function distanceMeters(aLat: number, aLng: number, bLat: number, bLng: number): number {
  const dLat = ((bLat - aLat) * Math.PI) / 180;
  const dLng = ((bLng - aLng) * Math.PI) / 180;
  const lat = ((aLat + bLat) / 2) * (Math.PI / 180);
  return Math.hypot(dLat * EARTH_RADIUS_M, dLng * EARTH_RADIUS_M * Math.cos(lat));
}

/** A vehicle that drives the fixture route; it loops so the demo never ends. */
export class SimulatedVehicle {
  private segment = 0;
  private progress = 0;
  private speedKmh: number;

  constructor(mode: Mode = "drive") {
    this.speedKmh = MODE_SPEED_KMH[mode];
  }

  setMode(mode: Mode): void {
    this.speedKmh = MODE_SPEED_KMH[mode];
  }

  tick(dtSeconds: number): VehicleState {
    let remaining = (this.speedKmh / 3.6) * dtSeconds;
    for (let guard = 0; guard < 64 && remaining > 0; guard += 1) {
      const [aLng, aLat] = ROUTE[this.segment];
      const [bLng, bLat] = ROUTE[(this.segment + 1) % ROUTE.length];
      const length = Math.max(distanceMeters(aLat, aLng, bLat, bLng), 0.5);
      const left = length * (1 - this.progress);
      if (remaining < left) {
        this.progress += remaining / length;
        remaining = 0;
      } else {
        remaining -= left;
        this.segment = (this.segment + 1) % ROUTE.length;
        this.progress = 0;
      }
    }

    const [aLng, aLat] = ROUTE[this.segment];
    const [bLng, bLat] = ROUTE[(this.segment + 1) % ROUTE.length];
    const lng = aLng + (bLng - aLng) * this.progress;
    const lat = aLat + (bLat - aLat) * this.progress;
    const headingDeg = ((Math.atan2(bLng - aLng, bLat - aLat) * 180) / Math.PI + 360) % 360;
    return { lng, lat, headingDeg, speedKmh: this.speedKmh };
  }
}
