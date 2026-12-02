import type { HazardKind } from '../api';
import { isHazardKind } from '../hazards';

export interface PendingHazardReport {
  idempotencyKey: string;
  createdAt: number;
  kind: HazardKind;
  lat: number;
  lon: number;
  attempts: number;
  lastAttemptAt: number | null;
}

const DB_NAME = 'pekwaab-offline';
const DB_VERSION = 1;
const STORE_NAME = 'hazard-reports';
// TODO(wasm): mirror of the domain's MAX_UPLOAD_ATTEMPTS until `sync_offline_hazards` is used.
export const MAX_UPLOAD_ATTEMPTS = 5;
const BASE_RETRY_DELAY_MS = 5_000;
const MAX_RETRY_DELAY_MS = 5 * 60_000;

let databasePromise: Promise<IDBDatabase> | null = null;

function openDatabase(): Promise<IDBDatabase> {
  if (databasePromise !== null) {
    return databasePromise;
  }
  databasePromise = new Promise<IDBDatabase>((resolve, reject) => {
    if (!('indexedDB' in window)) {
      databasePromise = null;
      reject(new Error('IndexedDB is not available in this browser.'));
      return;
    }
    const request = window.indexedDB.open(DB_NAME, DB_VERSION);
    request.onupgradeneeded = () => {
      const database = request.result;
      if (!database.objectStoreNames.contains(STORE_NAME)) {
        database.createObjectStore(STORE_NAME, { keyPath: 'idempotencyKey' });
      }
    };
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => {
      databasePromise = null;
      reject(request.error ?? new Error('Could not open the offline report database.'));
    };
    request.onblocked = () => {
      databasePromise = null;
      reject(new Error('The offline report database is blocked by another tab.'));
    };
  });
  return databasePromise;
}

function requestToPromise<T>(request: IDBRequest<T>): Promise<T> {
  return new Promise((resolve, reject) => {
    request.onsuccess = () => resolve(request.result);
    request.onerror = () =>
      reject(request.error ?? new Error('An offline database request failed.'));
  });
}

function transactionToPromise(transaction: IDBTransaction): Promise<void> {
  return new Promise((resolve, reject) => {
    transaction.oncomplete = () => resolve();
    transaction.onerror = () =>
      reject(transaction.error ?? new Error('An offline database transaction failed.'));
    transaction.onabort = () =>
      reject(transaction.error ?? new Error('An offline database transaction was aborted.'));
  });
}

async function withStore<T>(
  mode: IDBTransactionMode,
  action: (store: IDBObjectStore) => IDBRequest<T>,
): Promise<T> {
  const database = await openDatabase();
  const transaction = database.transaction(STORE_NAME, mode);
  const result = await requestToPromise(action(transaction.objectStore(STORE_NAME)));
  await transactionToPromise(transaction);
  return result;
}

function isPendingHazardReport(value: unknown): value is PendingHazardReport {
  if (typeof value !== 'object' || value === null) {
    return false;
  }
  const report = value as Record<string, unknown>;
  return (
    typeof report.idempotencyKey === 'string' &&
    typeof report.createdAt === 'number' &&
    typeof report.kind === 'string' &&
    isHazardKind(report.kind) &&
    typeof report.lat === 'number' &&
    typeof report.lon === 'number' &&
    typeof report.attempts === 'number' &&
    (report.lastAttemptAt === null || typeof report.lastAttemptAt === 'number')
  );
}

export async function listPendingHazardReports(): Promise<PendingHazardReport[]> {
  const raw = await withStore<unknown[]>(
    'readonly',
    (store) => store.getAll() as IDBRequest<unknown[]>,
  );
  return raw.filter(isPendingHazardReport).sort((a, b) => a.createdAt - b.createdAt);
}

export async function addPendingHazardReport(report: PendingHazardReport): Promise<void> {
  await withStore('readwrite', (store) => store.add(report));
}

export async function putPendingHazardReport(report: PendingHazardReport): Promise<void> {
  await withStore('readwrite', (store) => store.put(report));
}

export async function deletePendingHazardReport(idempotencyKey: string): Promise<void> {
  await withStore('readwrite', (store) => store.delete(idempotencyKey));
}

export function retryDelayMs(attempts: number): number {
  const exponent = Math.min(Math.max(attempts, 1) - 1, 6);
  return Math.min(MAX_RETRY_DELAY_MS, BASE_RETRY_DELAY_MS * 2 ** exponent);
}
