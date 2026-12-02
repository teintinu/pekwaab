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
import type { SimpleKey } from './i18n/en';

export interface HazardMeta {
  labelKey: SimpleKey;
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
  accident: { labelKey: 'hazard.kind.accident', color: '#dc2626', Icon: CarFront },
  hazard: { labelKey: 'hazard.kind.hazard', color: '#d97706', Icon: TriangleAlert },
  pothole: { labelKey: 'hazard.kind.pothole', color: '#7c3aed', Icon: CircleDot },
  road_closure: { labelKey: 'hazard.kind.road_closure', color: '#b91c1c', Icon: Ban },
  construction: { labelKey: 'hazard.kind.construction', color: '#ea580c', Icon: Construction },
  stopped_vehicle: { labelKey: 'hazard.kind.stopped_vehicle', color: '#0891b2', Icon: Car },
  flooding: { labelKey: 'hazard.kind.flooding', color: '#2563eb', Icon: Waves },
  debris: { labelKey: 'hazard.kind.debris', color: '#65a30d', Icon: Trash2 },
  animal: { labelKey: 'hazard.kind.animal', color: '#c026d3', Icon: PawPrint },
};

export function isHazardKind(value: string): value is HazardKind {
  return HAZARD_KINDS.some((kind) => kind === value);
}
