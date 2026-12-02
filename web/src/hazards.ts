import {
  Ban,
  Car,
  CarFront,
  CircleDot,
  Construction,
  PawPrint,
  TriangleAlert,
  Trash2,
  Waves,
} from 'lucide-react';
import type { LucideIcon } from 'lucide-react';
import type { HazardKind } from './api';

export interface HazardMeta {
  label: string;
  color: string;
  Icon: LucideIcon;
}

export const HAZARD_KINDS: readonly HazardKind[] = [
  'accident',
  'hazard',
  'pothole',
  'road_closure',
  'construction',
  'stopped_vehicle',
  'flooding',
  'debris',
  'animal',
];

export const HAZARD_META: Record<HazardKind, HazardMeta> = {
  accident: { label: 'Accident', color: '#dc2626', Icon: CarFront },
  hazard: { label: 'Hazard', color: '#d97706', Icon: TriangleAlert },
  pothole: { label: 'Pothole', color: '#7c3aed', Icon: CircleDot },
  road_closure: { label: 'Road closure', color: '#b91c1c', Icon: Ban },
  construction: { label: 'Construction', color: '#ea580c', Icon: Construction },
  stopped_vehicle: { label: 'Stopped vehicle', color: '#0891b2', Icon: Car },
  flooding: { label: 'Flooding', color: '#2563eb', Icon: Waves },
  debris: { label: 'Debris', color: '#65a30d', Icon: Trash2 },
  animal: { label: 'Animal', color: '#c026d3', Icon: PawPrint },
};

export function isHazardKind(value: string): value is HazardKind {
  return HAZARD_KINDS.some((kind) => kind === value);
}
