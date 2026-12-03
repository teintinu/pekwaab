import type { VehicleKind, VehicleProfile } from './api';
import { newId } from './id';

const STORAGE_KEY = 'pekwaab.garage.v1';

export interface GarageVehicle {
  id: string;
  label: string;
  kind: VehicleKind;
  profile: VehicleProfile;
  color?: string;
  icon?: string;
  model?: string;
}

export interface Garage {
  activeId: string | null;
  vehicles: GarageVehicle[];
}

const EMPTY: Garage = { activeId: null, vehicles: [] };

export function loadGarage(): Garage {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (raw === null) {
      return EMPTY;
    }
    const parsed = JSON.parse(raw) as Partial<Garage>;
    if (!Array.isArray(parsed.vehicles)) {
      return EMPTY;
    }
    const vehicles = parsed.vehicles.filter(
      (vehicle): vehicle is GarageVehicle =>
        typeof vehicle?.id === 'string' &&
        typeof vehicle.label === 'string' &&
        typeof vehicle.profile === 'object' &&
        vehicle.profile !== null,
    );
    const activeId =
      typeof parsed.activeId === 'string' &&
      vehicles.some((vehicle) => vehicle.id === parsed.activeId)
        ? parsed.activeId
        : (vehicles[0]?.id ?? null);
    return { activeId, vehicles };
  } catch {
    return EMPTY;
  }
}

export function saveGarage(garage: Garage): void {
  localStorage.setItem(STORAGE_KEY, JSON.stringify(garage));
}

export function activeVehicle(garage: Garage): GarageVehicle | null {
  return garage.vehicles.find((vehicle) => vehicle.id === garage.activeId) ?? null;
}

export interface VehicleStyle {
  color?: string;
  icon?: string;
  model?: string;
}

export function upsertVehicle(
  garage: Garage,
  profile: VehicleProfile,
  label: string,
  style?: VehicleStyle,
  id: string = newId(),
): Garage {
  const palette = ['#0f766e', '#2563eb', '#b45309', '#7c3aed', '#be123c', '#0369a1'];
  const entry: GarageVehicle = {
    id,
    label,
    kind: profile.kind,
    profile,
    color: style?.color ?? palette[garage.vehicles.length % palette.length],
    icon: style?.icon ?? (profile.kind === 'electric' ? 'zap' : profile.kind === 'combustion' ? 'fuel' : 'car'),
    model: style?.model,
  };
  const existing = garage.vehicles.findIndex((vehicle) => vehicle.id === id);
  const vehicles =
    existing === -1
      ? [...garage.vehicles, entry]
      : garage.vehicles.map((vehicle) => (vehicle.id === id ? entry : vehicle));
  const next = { activeId: id, vehicles };
  saveGarage(next);
  return next;
}

export function selectVehicle(garage: Garage, id: string): Garage {
  const next = { ...garage, activeId: id };
  saveGarage(next);
  return next;
}
