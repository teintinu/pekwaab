import { useEffect, useRef } from 'react';

/**
 * Keeps the latest value in a ref so long-lived callbacks (geolocation watches, fetches) can read
 * the current translator without restarting when the language changes.
 */
export function useLatest<T>(value: T) {
  const ref = useRef(value);
  useEffect(() => {
    ref.current = value;
  }, [value]);
  return ref;
}
