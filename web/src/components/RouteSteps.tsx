import {
  ArrowLeft,
  ArrowRight,
  ArrowUp,
  ArrowUpLeft,
  ArrowUpRight,
  CornerUpLeft,
  CornerUpRight,
  Flag,
  Merge,
  Navigation,
  RotateCw,
  Split,
} from 'lucide-react';
import type { ComponentType } from 'react';
import type { ManeuverKind, RouteStep, TurnModifier } from '../api';
import type { I18nContextValue } from '../i18n/types';
import { useI18n } from '../i18n/useI18n';
import { Panel } from './ui';

const MANEUVER_ICON: Record<ManeuverKind, ComponentType<{ className?: string }>> = {
  depart: Navigation,
  turn: ArrowUp,
  continue: ArrowUp,
  new_name: ArrowUp,
  merge: Merge,
  fork: Split,
  roundabout: RotateCw,
  ramp: ArrowUpRight,
  arrive: Flag,
  unknown: ArrowUp,
};

const TURN_ICON: Record<TurnModifier, ComponentType<{ className?: string }>> = {
  left: CornerUpLeft,
  right: CornerUpRight,
  slight_left: ArrowUpLeft,
  slight_right: ArrowUpRight,
  sharp_left: ArrowLeft,
  sharp_right: ArrowRight,
  straight: ArrowUp,
  u_turn: RotateCw,
};

function instruction(step: RouteStep, t: I18nContextValue['t']): string {
  const key = `route.step.${step.maneuver === 'new_name' ? 'newName' : step.maneuver}` as Parameters<
    I18nContextValue['t']
  >[0];
  const base = t(key);
  const withTurn =
    step.maneuver === 'turn' && step.modifier != null
      ? `${base} ${t(`route.direction.${camel(step.modifier)}` as Parameters<I18nContextValue['t']>[0])}`
      : base;
  const road = step.road_name?.trim();
  if (road === undefined || road.length === 0 || step.maneuver === 'arrive' || step.maneuver === 'depart') {
    return withTurn;
  }
  return `${withTurn} ${t('route.step.onto', { road })}`;
}

function camel(modifier: TurnModifier): string {
  return modifier.replace(/_([a-z])/g, (_, letter: string) => letter.toUpperCase());
}

export function RouteSteps({ steps }: { steps: readonly RouteStep[] }) {
  const { t, format } = useI18n();
  if (steps.length === 0) {
    return null;
  }
  return (
    <Panel title={t('route.steps')} icon={Navigation}>
      <ol className="space-y-1.5">
        {steps.map((step, index) => {
          const Icon =
            step.maneuver === 'turn' && step.modifier != null
              ? TURN_ICON[step.modifier]
              : MANEUVER_ICON[step.maneuver];
          return (
            <li
              key={`${index}-${step.instruction}`}
              className="flex items-start gap-2 rounded-lg px-1 py-1 text-sm"
            >
              <Icon className="mt-0.5 size-4 shrink-0 text-indigo-600 dark:text-indigo-400" />
              <span className="min-w-0 flex-1 text-slate-700 dark:text-slate-200">
                {instruction(step, t)}
              </span>
              <span className="shrink-0 text-xs tabular-nums text-slate-500 dark:text-slate-400">
                {format.distance(step.distance_m)}
              </span>
            </li>
          );
        })}
      </ol>
    </Panel>
  );
}
