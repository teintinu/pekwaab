import { Car, ChevronDown, Fuel, Plus, Zap } from 'lucide-react';
import { useState } from 'react';
import { putVehicle, type VehicleKind } from '../api';
import { activeVehicle, selectVehicle, type Garage } from '../garage';
import { useI18n } from '../i18n/useI18n';

interface VehicleSwitcherProps {
  garage: Garage;
  online: boolean;
  onChange: (garage: Garage) => void;
  onAdd: () => void;
}

function KindIcon({ kind }: { kind: VehicleKind }) {
  if (kind === 'electric') {
    return <Zap className="size-4" aria-hidden="true" />;
  }
  if (kind === 'combustion') {
    return <Fuel className="size-4" aria-hidden="true" />;
  }
  return <Car className="size-4" aria-hidden="true" />;
}

export function VehicleSwitcher({ garage, online, onChange, onAdd }: VehicleSwitcherProps) {
  const { t } = useI18n();
  const [open, setOpen] = useState(false);
  const [switching, setSwitching] = useState(false);
  const active = activeVehicle(garage);

  const choose = async (id: string) => {
    const vehicle = garage.vehicles.find((item) => item.id === id);
    if (vehicle === undefined) {
      return;
    }
    setSwitching(true);
    try {
      if (online) {
        await putVehicle(vehicle.profile).catch(() => null);
      }
      onChange(selectVehicle(garage, id));
      setOpen(false);
    } finally {
      setSwitching(false);
    }
  };

  if (active === null) {
    return null;
  }

  return (
    <div className="relative">
      <button
        type="button"
        onClick={() => setOpen((value) => !value)}
        aria-label={t('vehicle.switch')}
        aria-expanded={open}
        disabled={switching}
        className="flex max-w-[11rem] items-center gap-1.5 rounded-full border border-slate-200 bg-white px-2.5 py-1.5 text-xs font-medium text-slate-700 shadow-sm dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200"
      >
        <KindIcon kind={active.kind} />
        <span className="truncate">{active.label}</span>
        {garage.vehicles.length > 1 && (
          <span className="rounded-full bg-slate-100 px-1.5 text-[10px] dark:bg-slate-800">
            {garage.vehicles.length}
          </span>
        )}
        <ChevronDown className="size-3 shrink-0" aria-hidden="true" />
      </button>
      {open && (
        <div className="absolute right-0 z-30 mt-2 w-60 rounded-xl border border-slate-200 bg-white p-1.5 shadow-lg dark:border-slate-700 dark:bg-slate-900">
          {garage.vehicles.map((vehicle) => (
            <button
              key={vehicle.id}
              type="button"
              onClick={() => void choose(vehicle.id)}
              className={`flex w-full items-center gap-2 rounded-lg px-2 py-1.5 text-left text-xs ${
                vehicle.id === garage.activeId
                  ? 'bg-emerald-50 text-emerald-800 dark:bg-emerald-500/10 dark:text-emerald-300'
                  : 'text-slate-700 hover:bg-slate-100 dark:text-slate-200 dark:hover:bg-slate-800'
              }`}
            >
              <KindIcon kind={vehicle.kind} />
              <span className="truncate">{vehicle.label}</span>
            </button>
          ))}
          <button
            type="button"
            onClick={() => {
              setOpen(false);
              onAdd();
            }}
            className="mt-1 flex w-full items-center gap-2 rounded-lg border-t border-slate-200 px-2 py-1.5 text-left text-xs font-medium text-emerald-700 dark:border-slate-700 dark:text-emerald-400"
          >
            <Plus className="size-4" aria-hidden="true" />
            {t('vehicle.add')}
          </button>
        </div>
      )}
    </div>
  );
}
