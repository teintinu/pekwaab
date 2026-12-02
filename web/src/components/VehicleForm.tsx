import { Car, LoaderCircle, RefreshCw, Save } from 'lucide-react';
import { useCallback, useEffect, useState, type FormEvent } from 'react';
import {
  errorMessage,
  getVehicle,
  isRetryableApiError,
  putVehicle,
  type VehicleKind,
  type VehicleProfile,
} from '../api';
import { formatClockTime } from '../format';
import {
  loadCachedVehicleProfile,
  saveCachedVehicleProfile,
} from '../offline/vehicleCache';
import { Button, FIELD_CLASS, Panel } from './ui';

const VEHICLE_KINDS: readonly { value: VehicleKind; label: string }[] = [
  { value: 'electric', label: 'Electric' },
  { value: 'combustion', label: 'Combustion' },
  { value: 'hybrid', label: 'Hybrid' },
];

type NumericField =
  | 'battery_kwh_usable'
  | 'reference_consumption_wh_per_km'
  | 'fuel_l_per_100km'
  | 'tank_liters'
  | 'mass_kg'
  | 'drag_area'
  | 'battery_soc_percent';

interface NumberFieldDefinition {
  name: NumericField;
  label: string;
  unit: string;
  max?: number;
  maxError?: string;
}

const NUMBER_FIELD_DEFINITIONS: readonly NumberFieldDefinition[] = [
  { name: 'battery_kwh_usable', label: 'Usable battery', unit: 'kWh' },
  {
    name: 'reference_consumption_wh_per_km',
    label: 'Reference consumption',
    unit: 'Wh/km',
  },
  { name: 'fuel_l_per_100km', label: 'Fuel consumption', unit: 'L/100 km' },
  { name: 'tank_liters', label: 'Tank capacity', unit: 'L' },
  { name: 'mass_kg', label: 'Mass', unit: 'kg' },
  { name: 'drag_area', label: 'Drag area', unit: 'm²' },
  {
    name: 'battery_soc_percent',
    label: 'State of charge',
    unit: '%',
    max: 100,
    maxError: 'State of charge must be between 0 and 100.',
  },
];

type NumericValues = Record<NumericField, string>;
type FormErrors = Partial<Record<NumericField, string>>;

interface FormValues {
  kind: VehicleKind;
  numbers: NumericValues;
}

interface FormMessage {
  tone: 'success' | 'error' | 'warning';
  text: string;
}

function emptyForm(): FormValues {
  return {
    kind: 'electric',
    numbers: {
      battery_kwh_usable: '',
      reference_consumption_wh_per_km: '',
      fuel_l_per_100km: '',
      tank_liters: '',
      mass_kg: '',
      drag_area: '',
      battery_soc_percent: '',
    },
  };
}

function toInput(value: number | null): string {
  return value === null ? '' : String(value);
}

function profileToForm(profile: VehicleProfile): FormValues {
  return {
    kind: profile.kind,
    numbers: {
      battery_kwh_usable: toInput(profile.battery_kwh_usable),
      reference_consumption_wh_per_km: toInput(profile.reference_consumption_wh_per_km),
      fuel_l_per_100km: toInput(profile.fuel_l_per_100km),
      tank_liters: toInput(profile.tank_liters),
      mass_kg: toInput(profile.mass_kg),
      drag_area: toInput(profile.drag_area),
      battery_soc_percent: toInput(profile.battery_soc_percent),
    },
  };
}

function toOptionalNumber(value: string): number | null {
  const trimmed = value.trim();
  return trimmed === '' ? null : Number(trimmed);
}

function toProfile(values: FormValues): VehicleProfile {
  return {
    kind: values.kind,
    battery_kwh_usable: toOptionalNumber(values.numbers.battery_kwh_usable),
    reference_consumption_wh_per_km: toOptionalNumber(
      values.numbers.reference_consumption_wh_per_km,
    ),
    fuel_l_per_100km: toOptionalNumber(values.numbers.fuel_l_per_100km),
    tank_liters: toOptionalNumber(values.numbers.tank_liters),
    mass_kg: toOptionalNumber(values.numbers.mass_kg),
    drag_area: toOptionalNumber(values.numbers.drag_area),
    battery_soc_percent: toOptionalNumber(values.numbers.battery_soc_percent),
  };
}

function validateNumbers(numbers: NumericValues): FormErrors {
  const errors: FormErrors = {};
  for (const field of NUMBER_FIELD_DEFINITIONS) {
    const raw = numbers[field.name].trim();
    if (raw === '') {
      continue;
    }
    const value = Number(raw);
    if (!Number.isFinite(value)) {
      errors[field.name] = 'Enter a valid number.';
    } else if (value < 0) {
      errors[field.name] = 'Value cannot be negative.';
    } else if (field.max !== undefined && value > field.max) {
      errors[field.name] = field.maxError ?? `Value must be at most ${field.max}.`;
    }
  }
  return errors;
}

function isVehicleKind(value: string): value is VehicleKind {
  return VEHICLE_KINDS.some((kind) => kind.value === value);
}

interface VehicleFormProps {
  online: boolean;
}

export function VehicleForm({ online }: VehicleFormProps) {
  const [form, setForm] = useState<FormValues>(emptyForm);
  const [touched, setTouched] = useState<Partial<Record<NumericField, boolean>>>({});
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [profileExists, setProfileExists] = useState(false);
  const [message, setMessage] = useState<FormMessage | null>(null);

  const errors = validateNumbers(form.numbers);

  const load = useCallback(async (signal?: AbortSignal) => {
    setLoading(true);
    setMessage(null);
    setTouched({});
    if (!online) {
      const cached = loadCachedVehicleProfile();
      if (cached !== null) {
        setForm(profileToForm(cached.profile));
        setProfileExists(true);
        setMessage({
          tone: 'warning',
          text: `Offline — using the profile saved on this device at ${formatClockTime(cached.savedAt)}.`,
        });
      } else {
        setForm(emptyForm());
        setProfileExists(false);
        setMessage({
          tone: 'warning',
          text: 'Offline — no vehicle profile is saved on this device yet.',
        });
      }
      setLoading(false);
      return;
    }
    try {
      const profile = await getVehicle(signal);
      if (signal?.aborted) {
        return;
      }
      if (profile !== null) {
        setForm(profileToForm(profile));
        setProfileExists(true);
        saveCachedVehicleProfile(profile);
      } else {
        const cached = loadCachedVehicleProfile();
        if (cached !== null) {
          setForm(profileToForm(cached.profile));
          setProfileExists(true);
          setMessage({
            tone: 'warning',
            text: `The API has no saved profile. Showing the profile stored on this device at ${formatClockTime(cached.savedAt)}. Save to upload it.`,
          });
        } else {
          setForm(emptyForm());
          setProfileExists(false);
        }
      }
    } catch (requestError) {
      if (!signal?.aborted) {
        const cached = loadCachedVehicleProfile();
        if (isRetryableApiError(requestError) && cached !== null) {
          setForm(profileToForm(cached.profile));
          setProfileExists(true);
          setMessage({
            tone: 'warning',
            text: `API unreachable — using the profile saved on this device at ${formatClockTime(cached.savedAt)}.`,
          });
        } else {
          setMessage({ tone: 'error', text: errorMessage(requestError) });
        }
      }
    } finally {
      if (!signal?.aborted) {
        setLoading(false);
      }
    }
  }, [online]);

  useEffect(() => {
    const controller = new AbortController();
    void load(controller.signal);
    return () => controller.abort();
  }, [load]);

  const updateNumber = (name: NumericField, value: string) => {
    setForm((current) => ({
      ...current,
      numbers: { ...current.numbers, [name]: value },
    }));
  };

  const handleKindChange = (value: string) => {
    if (isVehicleKind(value)) {
      setForm((current) => ({ ...current, kind: value }));
    }
  };

  const handleSubmit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (Object.keys(errors).length > 0) {
      const nextTouched: Partial<Record<NumericField, boolean>> = {};
      for (const field of NUMBER_FIELD_DEFINITIONS) {
        nextTouched[field.name] = true;
      }
      setTouched(nextTouched);
      return;
    }

    const profile = toProfile(form);
    if (!online) {
      saveCachedVehicleProfile(profile);
      setProfileExists(true);
      setTouched({});
      setMessage({
        tone: 'warning',
        text: 'Saved on this device. Reconnect and save again to upload it to the API.',
      });
      return;
    }

    setSaving(true);
    setMessage(null);
    try {
      const saved = await putVehicle(profile);
      saveCachedVehicleProfile(saved ?? profile);
      if (saved !== null) {
        setForm(profileToForm(saved));
      }
      setProfileExists(true);
      setTouched({});
      setMessage({ tone: 'success', text: 'Vehicle profile saved.' });
    } catch (requestError) {
      if (isRetryableApiError(requestError)) {
        saveCachedVehicleProfile(profile);
        setProfileExists(true);
        setTouched({});
        setMessage({
          tone: 'warning',
          text: 'The API is unreachable. Saved on this device only; save again when online to upload it.',
        });
      } else {
        setMessage({ tone: 'error', text: errorMessage(requestError) });
      }
    } finally {
      setSaving(false);
    }
  };

  const disabled = loading || saving;

  return (
    <Panel title="Vehicle profile" icon={Car}>
      <form onSubmit={handleSubmit} noValidate className="space-y-3">
        <div className="space-y-1">
          <label
            htmlFor="vehicle-kind"
            className="text-xs font-medium text-slate-600 dark:text-slate-300"
          >
            Vehicle kind
          </label>
          <select
            id="vehicle-kind"
            value={form.kind}
            onChange={(event) => handleKindChange(event.target.value)}
            disabled={disabled}
            className={FIELD_CLASS}
          >
            {VEHICLE_KINDS.map((kind) => (
              <option key={kind.value} value={kind.value}>
                {kind.label}
              </option>
            ))}
          </select>
        </div>

        <div className="grid grid-cols-2 gap-2.5">
          {NUMBER_FIELD_DEFINITIONS.map((field) => {
            const error = touched[field.name] === true ? errors[field.name] : undefined;
            const inputId = `vehicle-${field.name}`;
            return (
              <div key={field.name} className="space-y-1">
                <label
                  htmlFor={inputId}
                  className="flex items-baseline justify-between gap-1 text-[11px] font-medium text-slate-600 dark:text-slate-300"
                >
                  <span>{field.label}</span>
                  <span className="shrink-0 text-[10px] font-normal text-slate-400 dark:text-slate-500">
                    {field.unit}
                  </span>
                </label>
                <input
                  id={inputId}
                  type="number"
                  inputMode="decimal"
                  min="0"
                  step="any"
                  max={field.max}
                  placeholder="—"
                  value={form.numbers[field.name]}
                  onChange={(event) => updateNumber(field.name, event.target.value)}
                  onBlur={() =>
                    setTouched((current) => ({ ...current, [field.name]: true }))
                  }
                  disabled={disabled}
                  aria-invalid={error !== undefined}
                  aria-describedby={error !== undefined ? `${inputId}-error` : undefined}
                  className={FIELD_CLASS}
                />
                {error !== undefined && (
                  <p
                    id={`${inputId}-error`}
                    className="text-[11px] font-medium text-rose-700 dark:text-rose-400"
                  >
                    {error}
                  </p>
                )}
              </div>
            );
          })}
        </div>

        <p className="text-[11px] leading-snug text-slate-500 dark:text-slate-400">
          {loading
            ? 'Loading the saved profile…'
            : !online
              ? 'Offline — changes are stored on this device only.'
              : profileExists
                ? 'Leave fields empty when they do not apply to this vehicle.'
                : 'No vehicle profile saved yet. Fill in the fields and save.'}
        </p>

        {message !== null && (
          <p
            role={message.tone === 'error' ? 'alert' : 'status'}
            className={`text-xs font-medium ${
              message.tone === 'error'
                ? 'text-rose-700 dark:text-rose-400'
                : message.tone === 'warning'
                  ? 'text-amber-700 dark:text-amber-400'
                  : 'text-emerald-700 dark:text-emerald-400'
            }`}
          >
            {message.text}
          </p>
        )}

        <div className="flex gap-2">
          <Button
            className="flex-1"
            onClick={() => void load()}
            disabled={disabled}
            aria-label="Reload vehicle profile from the API"
          >
            {loading ? (
              <LoaderCircle className="size-4 animate-spin" aria-hidden="true" />
            ) : (
              <RefreshCw className="size-4" aria-hidden="true" />
            )}
            Reload
          </Button>
          <Button type="submit" variant="primary" className="flex-1" disabled={disabled}>
            {saving ? (
              <LoaderCircle className="size-4 animate-spin" aria-hidden="true" />
            ) : (
              <Save className="size-4" aria-hidden="true" />
            )}
            {saving ? 'Saving…' : 'Save profile'}
          </Button>
        </div>
      </form>
    </Panel>
  );
}
