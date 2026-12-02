import type { Formatters } from '../format';
import { bboxCenter, type Bbox } from '../geo';
import type { Translate } from '../i18n/en';
import type { RoutePlan } from './routeCache';

/** Label for a downloaded map area, based on its centre. */
export function mapAreaLabel(bbox: Bbox, format: Formatters, t: Translate): string {
  return t('offline.library.mapNear', {
    coordinates: format.coordinates(bboxCenter(bbox)),
  });
}

/** Destination of a saved route as the localised coordinate text shown in its label. */
export function routeDestinationLabel(plan: RoutePlan, format: Formatters): string {
  const destination = plan.route.geometry.at(-1);
  return destination === undefined ? '' : format.coordinates(destination);
}

/** Label for the cached route plan asset. */
export function routeLabel(plan: RoutePlan, format: Formatters, t: Translate): string {
  return t('offline.library.routeTo', {
    destination: routeDestinationLabel(plan, format),
  });
}

/** Label for the map area downloaded around a saved route. */
export function routeCorridorLabel(
  plan: RoutePlan,
  format: Formatters,
  t: Translate,
): string {
  return t('offline.library.routeCorridor', {
    destination: routeDestinationLabel(plan, format),
  });
}
