import { Car, ChevronDown, ChevronRight, LoaderCircle, RefreshCw, Save } from 'lucide-react';
import { VEHICLE_GLYPHS, VehicleGlyph } from './VehicleGlyph';
import { useCallback, useEffect, useState, type FormEvent } from 'react';
import {
  errorMessage,
  getVehicle,
  isRetryableApiError,
  putVehicle,
  searchVehicleModels,
  type ConnectorType,
  type EnergySource,
  type VehicleKind,
  type VehicleProfile,
  type VehicleModel,
} from '../api';
import { useI18n } from '../i18n/useI18n';
import {
  loadCachedVehicleProfile,
  saveCachedVehicleProfile,
} from '../offline/vehicleCache';
import type { SimpleKey } from '../i18n/en';
import { useLatest } from '../hooks/useLatest';
import { Button, FIELD_CLASS, Panel } from './ui';

const ENERGY_SOURCES: readonly { value: EnergySource; labelKey: SimpleKey }[] = [
  { value: 'electric', labelKey: 'energy.electric' },
  { value: 'gasoline', labelKey: 'energy.gasoline' },
  { value: 'ethanol', labelKey: 'energy.ethanol' },
  { value: 'diesel', labelKey: 'energy.diesel' },
  { value: 'cng', labelKey: 'energy.cng' },
];

type NumericField =
  | 'battery_kwh_usable'
  | 'reference_consumption_wh_per_km'
  | 'fuel_l_per_100km'
  | 'tank_liters'
  | 'mass_kg'
  | 'drag_area'
  | 'battery_soc_percent'
  | 'tank_percent'
  | 'max_charge_power_kw';

interface NumberFieldDefinition {
  name: NumericField;
  labelKey: SimpleKey;
  unitKey: SimpleKey;
  max?: number;
  maxErrorKey?: SimpleKey;
}

const NUMBER_FIELD_DEFINITIONS: readonly NumberFieldDefinition[] = [
  { name: 'battery_kwh_usable', labelKey: 'vehicle.field.battery', unitKey: 'unit.kwh' },
  {
    name: 'reference_consumption_wh_per_km',
    labelKey: 'vehicle.field.referenceConsumption',
    unitKey: 'unit.whPerKm',
  },
  {
    name: 'fuel_l_per_100km',
    labelKey: 'vehicle.field.fuelConsumption',
    unitKey: 'unit.litersPer100Km',
  },
  { name: 'tank_liters', labelKey: 'vehicle.field.tank', unitKey: 'unit.liters' },
  { name: 'mass_kg', labelKey: 'vehicle.field.mass', unitKey: 'unit.kg' },
  { name: 'drag_area', labelKey: 'vehicle.field.dragArea', unitKey: 'unit.squareMeters' },
];

type NumericValues = Record<NumericField, string>;
type FormErrors = Partial<Record<NumericField, string>>;

interface FormValues {
  kind: VehicleKind;
  sources: EnergySource[];
  connectors: ConnectorType[];
  consumption: Partial<Record<EnergySource, string>>;
  states: Partial<Record<EnergySource, string>>;
  numbers: NumericValues;
}

interface FormMessage {
  tone: 'success' | 'error' | 'warning';
  text: string;
}

function emptyForm(): FormValues {
  return {
    kind: 'electric',
    sources: ['electric'],
    connectors: ['ccs2'],
    consumption: {},
    states: {},
    numbers: {
      battery_kwh_usable: '',
      reference_consumption_wh_per_km: '',
      fuel_l_per_100km: '',
      tank_liters: '',
      mass_kg: '',
      drag_area: '',
      battery_soc_percent: '',
      tank_percent: '',
      max_charge_power_kw: '',
    },
  };
}

function toInput(value: number | null): string {
  return value === null ? '' : String(value);
}

function profileToForm(profile: VehicleProfile): FormValues {
  const sources = profile.energy_sources ?? (profile.kind === 'electric' ? ['electric'] : profile.kind === 'hybrid' ? ['electric', 'gasoline'] : ['gasoline']);
  return {
    kind: profile.kind,
    sources,
    connectors: profile.connectors ?? (profile.connector ? [profile.connector] : ['ccs2']),
    consumption: Object.fromEntries((profile.consumption_per_source ?? []).map((item) => [item.source, String(item.value_per_100km)])),
    states: Object.fromEntries((profile.energy_state_per_source ?? []).map((item) => [item.source, String(item.percent)])),
    numbers: {
      battery_kwh_usable: toInput(profile.battery_kwh_usable),
      reference_consumption_wh_per_km: toInput(profile.reference_consumption_wh_per_km),
      fuel_l_per_100km: toInput(profile.fuel_l_per_100km),
      tank_liters: toInput(profile.tank_liters),
      mass_kg: toInput(profile.mass_kg),
      drag_area: toInput(profile.drag_area),
      battery_soc_percent: toInput(profile.battery_soc_percent),
      tank_percent: toInput(profile.tank_percent ?? null),
      max_charge_power_kw: toInput(profile.max_charge_power_kw ?? null),
    },
  };
}

function toOptionalNumber(value: string): number | null {
  const trimmed = value.trim();
  return trimmed === '' ? null : Number(trimmed);
}

function toProfile(values: FormValues): VehicleProfile {
  const hasElectric = values.sources.includes('electric');
  const hasLiquid = values.sources.some((source) => source !== 'electric');
  const kind: VehicleKind = hasElectric ? (hasLiquid ? 'hybrid' : 'electric') : 'combustion';
  return {
    kind,
    energy_sources: values.sources,
    connector: hasElectric ? (values.connectors[0] ?? null) : null,
    connectors: hasElectric ? values.connectors : [],
    consumption_per_source: values.sources
      .filter((source) => values.consumption[source]?.trim())
      .map((source) => ({ source, value_per_100km: Number(values.consumption[source]) })),
    battery_kwh_usable: toOptionalNumber(values.numbers.battery_kwh_usable),
    reference_consumption_wh_per_km: toOptionalNumber(
      values.numbers.reference_consumption_wh_per_km,
    ),
    fuel_l_per_100km: toOptionalNumber(values.numbers.fuel_l_per_100km),
    tank_liters: toOptionalNumber(values.numbers.tank_liters),
    mass_kg: toOptionalNumber(values.numbers.mass_kg),
    drag_area: toOptionalNumber(values.numbers.drag_area),
    battery_soc_percent: toOptionalNumber(values.numbers.battery_soc_percent),
    tank_percent: toOptionalNumber(values.numbers.tank_percent),
    max_charge_power_kw: toOptionalNumber(values.numbers.max_charge_power_kw),
  };
}

function validateNumbers(
  numbers: NumericValues,
  t: (key: SimpleKey, params?: Record<string, string | number>) => string,
): FormErrors {
  const errors: FormErrors = {};
  for (const field of NUMBER_FIELD_DEFINITIONS) {
    const raw = numbers[field.name].trim();
    if (raw === '') {
      continue;
    }
    const value = Number(raw);
    if (!Number.isFinite(value)) {
      errors[field.name] = t('vehicle.error.number');
    } else if (value < 0) {
      errors[field.name] = t('vehicle.error.negative');
    } else if (field.max !== undefined && value > field.max) {
      errors[field.name] =
        field.maxErrorKey !== undefined
          ? t(field.maxErrorKey)
          : t('vehicle.error.max', { max: field.max });
    }
  }
  return errors;
}

interface VehicleFormProps {
  online: boolean;
  initialLabel?: string;
  initialIcon?: string;
  initialModel?: string;
  onSaved?: (profile: VehicleProfile, label: string, style?: { color: string; icon: string; model?: string }) => void;
}

function modelLabel(model: VehicleModel): string {
  return `${model.make} ${model.model}${model.year === null ? '' : ` (${model.year})`}`;
}

function modelToNumbers(model: VehicleModel): NumericValues {
  return {
    battery_kwh_usable: toInput(model.battery_kwh_usable),
    reference_consumption_wh_per_km: toInput(model.reference_consumption_wh_per_km),
    fuel_l_per_100km: toInput(model.fuel_l_per_100km),
    tank_liters: toInput(model.tank_liters),
    mass_kg: toInput(model.mass_kg),
    drag_area: toInput(model.drag_area),
    battery_soc_percent: '',
    tank_percent: '',
    max_charge_power_kw: '',
  };
}

export function VehicleForm({ online, initialLabel, initialIcon, initialModel, onSaved }: VehicleFormProps) {
  const [modelQuery, setModelQuery] = useState('');
  const [models, setModels] = useState<VehicleModel[]>([]);
  const [selectedModel, setSelectedModel] = useState<string | null>(initialModel ?? null);
  const [color, setColor] = useState('#0f766e');
  const [vehicleIcon, setVehicleIcon] = useState(initialIcon ?? 'car');
  const [name, setName] = useState(initialLabel ?? '');
  const [openSources, setOpenSources] = useState<Partial<Record<EnergySource, boolean>>>({ electric: true });
  const { t, format } = useI18n();
  const tRef = useLatest(t);
  const formatRef = useLatest(format);
  const [form, setForm] = useState<FormValues>(emptyForm);
  const [touched, setTouched] = useState<Partial<Record<NumericField, boolean>>>({});
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [profileExists, setProfileExists] = useState(false);
  const [message, setMessage] = useState<FormMessage | null>(null);

  const errors = validateNumbers(form.numbers, t);
  const hasElectric = form.sources.includes('electric');
  const hasLiquid = form.sources.some((source) => source !== 'electric');
  const visibleFields = NUMBER_FIELD_DEFINITIONS.filter((field) => {
    if (['battery_kwh_usable', 'reference_consumption_wh_per_km', 'battery_soc_percent'].includes(field.name)) {
      return hasElectric;
    }
    if (['fuel_l_per_100km', 'tank_liters', 'tank_percent'].includes(field.name)) {
      return hasLiquid;
    }
    return true;
  });

  const load = useCallback(
    async (signal?: AbortSignal) => {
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
            text: tRef.current('vehicle.offlineCached', {
              time: formatRef.current.clockTime(cached.savedAt),
            }),
          });
        } else {
          setForm(emptyForm());
          setProfileExists(false);
          setMessage({
            tone: 'warning',
            text: tRef.current('vehicle.offlineNoProfile'),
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
              text: tRef.current('vehicle.apiEmptyCached', {
                time: formatRef.current.clockTime(cached.savedAt),
              }),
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
              text: tRef.current('vehicle.apiUnreachableCached', {
                time: formatRef.current.clockTime(cached.savedAt),
              }),
            });
          } else {
            setMessage({ tone: 'error', text: errorMessage(requestError, tRef.current) });
          }
        }
      } finally {
        if (!signal?.aborted) {
          setLoading(false);
        }
      }
    },
    [online, formatRef, tRef],
  );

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


  useEffect(() => {
    if (!online) {
      return;
    }
    const controller = new AbortController();
    const timer = window.setTimeout(() => {
      void searchVehicleModels(modelQuery, controller.signal)
        .then((next) => {
          if (!controller.signal.aborted) {
            setModels(next);
          }
        })
        .catch(() => undefined);
    }, 180);
    return () => {
      window.clearTimeout(timer);
      controller.abort();
    };
  }, [modelQuery, online]);

  const applyModel = (model: VehicleModel) => {
    const sources: EnergySource[] = model.kind === 'electric' ? ['electric'] : model.kind === 'hybrid' ? ['electric', 'gasoline'] : ['gasoline'];
    setForm({ kind: model.kind, sources, connectors: ['ccs2'], consumption: form.consumption, states: form.states, numbers: modelToNumbers(model) });
    setSelectedModel(modelLabel(model));
    setTouched({});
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
        text: t('vehicle.savedOnDevice'),
      });
      onSaved?.(profile, name.trim() || selectedModel || t('vehicle.defaultLabel'), { color, icon: vehicleIcon, model: selectedModel ?? initialModel });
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
      setMessage({ tone: 'success', text: t('vehicle.saved') });
      onSaved?.(
        saved ?? profile,
        name.trim() || selectedModel || t('vehicle.defaultLabel'),
      );
    } catch (requestError) {
      if (isRetryableApiError(requestError)) {
        saveCachedVehicleProfile(profile);
        setProfileExists(true);
        setTouched({});
        setMessage({
          tone: 'warning',
          text: t('vehicle.savedOfflineAfterError'),
        });
      } else {
        setMessage({ tone: 'error', text: errorMessage(requestError, t) });
      }
    } finally {
      setSaving(false);
    }
  };

  const disabled = loading || saving;

  return (
    <Panel title={t('vehicle.panel')} icon={Car}>
      <form onSubmit={handleSubmit} noValidate className="space-y-3">
        <label className="block text-xs font-medium text-slate-600 dark:text-slate-300">
          Nome do veículo
          <input
            type="text"
            value={name}
            onChange={(event) => setName(event.target.value)}
            placeholder="Ex.: MG4 da família"
            className={FIELD_CLASS}
            disabled={disabled}
          />
        </label>

        <details className="rounded-xl border border-slate-200 bg-white p-2 text-xs dark:border-slate-700 dark:bg-slate-900" open={!profileExists}>
          <summary className="cursor-pointer font-medium text-slate-600 dark:text-slate-300">
            {selectedModel ?? initialModel ?? (profileExists ? name || initialLabel || 'Modelo' : 'Escolher modelo')}
          </summary>
        <div className="mt-2 space-y-1">
          <label
            htmlFor="vehicle-model-search"
            className="text-xs font-medium text-slate-600 dark:text-slate-300"
          >
            {t('vehicle.searchLabel')}
          </label>
          <input
            id="vehicle-model-search"
            type="search"
            value={modelQuery}
            onChange={(event) => setModelQuery(event.target.value)}
            placeholder={t('vehicle.searchPlaceholder')}
            disabled={disabled}
            className={FIELD_CLASS}
          />
          {selectedModel !== null && (
            <p className="text-[11px] font-medium text-emerald-700 dark:text-emerald-400">
              {selectedModel}
            </p>
          )}
          {models.length > 0 && (
            <div className="max-h-40 space-y-1 overflow-y-auto">
              {models.slice(0, 6).map((model) => (
                <button
                  key={model.id}
                  type="button"
                  onClick={() => applyModel(model)}
                  className="w-full rounded-lg border border-slate-200 bg-white px-2 py-1.5 text-left text-[11px] text-slate-700 hover:border-emerald-600 hover:bg-emerald-50 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200 dark:hover:border-emerald-400 dark:hover:bg-emerald-500/10"
                >
                  {modelLabel(model)}
                  <span className="ml-1 text-slate-400">· {t(`vehicle.kind.${model.kind}` as SimpleKey)}</span>
                </button>
              ))}
            </div>
          )}
          <p className="text-[10px] leading-snug text-slate-500 dark:text-slate-400">
            {t('vehicle.searchHint')}
          </p>
          </div>
        </details>

        <fieldset className="space-y-2">
          <legend className="text-xs font-medium text-slate-600 dark:text-slate-300">
            {t('vehicle.energySources')}
          </legend>
          {ENERGY_SOURCES.map((source) => {
            const active = form.sources.includes(source.value);
            const open = active && (openSources[source.value] ?? true);
            return (
              <div key={source.value} className="overflow-hidden rounded-xl border border-slate-200 bg-white dark:border-slate-700 dark:bg-slate-900">
                <div className={`flex items-center gap-2 px-2.5 py-2 ${active ? 'bg-emerald-50/60 dark:bg-emerald-500/10' : ''}`}>
                  <input
                    type="checkbox"
                    checked={active}
                    disabled={disabled}
                    aria-label={t(source.labelKey)}
                    onChange={() => {
                      setForm((current) => {
                        const includes = current.sources.includes(source.value);
                        const sources = includes
                          ? current.sources.filter((item) => item !== source.value)
                          : [...current.sources, source.value];
                        return sources.length === 0 ? current : { ...current, sources };
                      });
                      setOpenSources((current) => ({ ...current, [source.value]: !active }));
                    }}
                  />
                  <button
                    type="button"
                    disabled={!active}
                    onClick={() => setOpenSources((current) => ({ ...current, [source.value]: !open }))}
                    className="flex flex-1 items-center gap-1.5 text-left text-xs font-semibold text-slate-700 disabled:opacity-50 dark:text-slate-200"
                  >
                    {open ? <ChevronDown className="size-3.5" /> : <ChevronRight className="size-3.5" />}
                    {t(source.labelKey)}
                  </button>
                </div>
                {open && (
                  <div className="grid grid-cols-2 gap-2.5 border-t border-slate-200 p-2.5 dark:border-slate-700">
                    <label className="text-[11px] font-medium text-slate-600 dark:text-slate-300">
                      Consumo médio ({source.value === 'electric' ? 'kWh' : source.value === 'cng' ? 'kg' : 'L'}/100 km)
                      <input type="number" min="0" step="0.1" value={form.consumption[source.value] ?? ''} onChange={(event) => setForm((current) => ({ ...current, consumption: { ...current.consumption, [source.value]: event.target.value } }))} className={FIELD_CLASS} />
                    </label>
                    <label className="text-[11px] font-medium text-slate-600 dark:text-slate-300">
                      {source.value === 'electric' ? 'Carga da bateria' : 'Combustível restante'} (%)
                      <input type="number" min="0" max="100" step="1" value={form.states[source.value] ?? ''} onChange={(event) => setForm((current) => ({ ...current, states: { ...current.states, [source.value]: event.target.value } }))} className={FIELD_CLASS} />
                    </label>
                    {source.value === 'electric' && (
                      <div className="col-span-2">
                        <p className="mb-1 text-[11px] font-medium text-slate-600 dark:text-slate-300">{t('vehicle.field.connector')}</p>
                        <div className="flex flex-wrap gap-2">
                          {(['ccs2', 'type2', 'chademo', 'nacs', 'schuko'] as ConnectorType[]).map((connector) => (
                            <label key={connector} className="inline-flex items-center gap-1 rounded-full border border-slate-300 px-2 py-1 text-[11px] dark:border-slate-700">
                              <input type="checkbox" checked={form.connectors.includes(connector)} disabled={disabled} onChange={(event) => setForm((current) => ({ ...current, connectors: event.target.checked ? [...current.connectors, connector] : current.connectors.filter((item) => item !== connector) }))} />
                              {connector === 'ccs2' ? 'CCS2' : connector === 'type2' ? 'Type 2' : connector === 'chademo' ? 'CHAdeMO' : connector === 'nacs' ? 'NACS' : 'Schuko'}
                            </label>
                          ))}
                        </div>
                      </div>
                    )}
                  </div>
                )}
              </div>
            );
          })}
        </fieldset>

        <div className="grid grid-cols-2 gap-2.5">
          {visibleFields.map((field) => {
            const error = touched[field.name] === true ? errors[field.name] : undefined;
            const inputId = `vehicle-${field.name}`;
            return (
              <div key={field.name} className="space-y-1">
                <label
                  htmlFor={inputId}
                  className="flex items-baseline justify-between gap-1 text-[11px] font-medium text-slate-600 dark:text-slate-300"
                >
                  <span>{t(field.labelKey)}</span>
                  <span className="shrink-0 text-[10px] font-normal text-slate-400 dark:text-slate-500">
                    {t(field.unitKey)}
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
            ? t('vehicle.loadingHint')
            : !online
              ? t('vehicle.offlineHint')
              : profileExists
                ? t('vehicle.filledHint')
                : t('vehicle.emptyHint')}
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

        <div className="grid grid-cols-2 gap-2.5">
          <div className="text-[11px] font-medium text-slate-600 dark:text-slate-300">
            Cor
            <div className="mt-1 flex flex-wrap gap-1.5">
              {['#0f766e', '#2563eb', '#b45309', '#7c3aed', '#be123c', '#0369a1'].map((value) => (
                <button key={value} type="button" aria-label={value} onClick={() => setColor(value)} className={`size-6 rounded-full border-2 ${color === value ? 'border-slate-900 dark:border-white' : 'border-transparent'}`} style={{ backgroundColor: value }} />
              ))}
            </div>
          </div>
          <div className="text-[11px] font-medium text-slate-600 dark:text-slate-300">
            Ícone
            <div className="mt-1 flex flex-wrap gap-1">
              {VEHICLE_GLYPHS.map((glyph) => (
                <button key={glyph.id} type="button" title={glyph.label} aria-label={glyph.label} onClick={() => setVehicleIcon(glyph.id)} className={`grid size-8 place-items-center rounded-lg border ${vehicleIcon === glyph.id ? 'border-emerald-600 bg-emerald-50 text-emerald-800' : 'border-slate-200 bg-white text-slate-600'}`}>
                  <VehicleGlyph icon={glyph.id} />
                </button>
              ))}
            </div>
          </div>
        </div>

        <div className="flex gap-2">
          <Button
            className="flex-1"
            onClick={() => void load()}
            disabled={disabled}
            aria-label={t('vehicle.reloadAria')}
          >
            {loading ? (
              <LoaderCircle className="size-4 animate-spin" aria-hidden="true" />
            ) : (
              <RefreshCw className="size-4" aria-hidden="true" />
            )}
            {t('vehicle.reload')}
          </Button>
          <Button type="submit" variant="primary" className="flex-1" disabled={disabled}>
            {saving ? (
              <LoaderCircle className="size-4 animate-spin" aria-hidden="true" />
            ) : (
              <Save className="size-4" aria-hidden="true" />
            )}
            {saving ? t('vehicle.saving') : t('vehicle.save')}
          </Button>
        </div>
      </form>
    </Panel>
  );
}
