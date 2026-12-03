import { Bike, Bus, Car, CarFront, Tractor, Truck } from 'lucide-react';

const GLYPHS = {
  car: Car,
  'car-front': CarFront,
  truck: Truck,
  bus: Bus,
  bike: Bike,
  tractor: Tractor,
} as const;

export type VehicleGlyphName = keyof typeof GLYPHS;

export const VEHICLE_GLYPHS: readonly { id: VehicleGlyphName; label: string }[] = [
  { id: 'car', label: 'Carro' },
  { id: 'car-front', label: 'Carro esportivo' },
  { id: 'truck', label: 'Caminhão' },
  { id: 'bus', label: 'Ônibus' },
  { id: 'bike', label: 'Moto/bicicleta' },
  { id: 'tractor', label: 'Trator' },
];

export function VehicleGlyph({ icon, className = 'size-4' }: { icon?: string; className?: string }) {
  const Glyph = GLYPHS[(icon ?? 'car') as VehicleGlyphName] ?? Car;
  return <Glyph className={className} aria-hidden="true" />;
}
