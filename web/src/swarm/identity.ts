/**
 * Device identity for peer messages: an ECDSA P-256 key pair kept in IndexedDB.
 *
 * The public key travels with every message; receivers verify the signature before showing or
 * re-gossiping it. This is not a backend account, it only proves that the same device authored the
 * reports it sends through the swarm.
 */

const DATABASE = 'pekwaab-swarm';
const STORE = 'identity';
const RECORD = 'device';

export interface SwarmIdentity {
  id: string;
  publicKeyJwk: JsonWebKey;
  privateKey: CryptoKey;
}

interface StoredIdentity {
  id: string;
  publicKeyJwk: JsonWebKey;
  privateKeyPkcs8: ArrayBuffer;
}

function openDatabase(): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    const request = indexedDB.open(DATABASE, 1);
    request.onupgradeneeded = () => {
      request.result.createObjectStore(STORE);
    };
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
}

async function readStored(): Promise<StoredIdentity | null> {
  const database = await openDatabase();
  return new Promise((resolve, reject) => {
    const transaction = database.transaction(STORE, 'readonly');
    const request = transaction.objectStore(STORE).get(RECORD);
    request.onsuccess = () => resolve((request.result as StoredIdentity | undefined) ?? null);
    request.onerror = () => reject(request.error);
  });
}

async function writeStored(identity: StoredIdentity): Promise<void> {
  const database = await openDatabase();
  await new Promise<void>((resolve, reject) => {
    const transaction = database.transaction(STORE, 'readwrite');
    transaction.objectStore(STORE).put(identity, RECORD);
    transaction.oncomplete = () => resolve();
    transaction.onerror = () => reject(transaction.error);
  });
}

async function fingerprint(publicKeyJwk: JsonWebKey): Promise<string> {
  const bytes = new TextEncoder().encode(JSON.stringify(publicKeyJwk));
  const digest = await crypto.subtle.digest('SHA-256', bytes);
  return Array.from(new Uint8Array(digest).slice(0, 8))
    .map((byte) => byte.toString(16).padStart(2, '0'))
    .join('');
}

export async function loadIdentity(): Promise<SwarmIdentity> {
  const stored = await readStored();
  if (stored !== null) {
    const privateKey = await crypto.subtle.importKey(
      'pkcs8',
      stored.privateKeyPkcs8,
      { name: 'ECDSA', namedCurve: 'P-256' },
      false,
      ['sign'],
    );
    return { id: stored.id, publicKeyJwk: stored.publicKeyJwk, privateKey };
  }
  const pair = await crypto.subtle.generateKey({ name: 'ECDSA', namedCurve: 'P-256' }, true, [
    'sign',
    'verify',
  ]);
  const publicKeyJwk = await crypto.subtle.exportKey('jwk', pair.publicKey);
  const privateKeyPkcs8 = await crypto.subtle.exportKey('pkcs8', pair.privateKey);
  const id = await fingerprint(publicKeyJwk);
  await writeStored({ id, publicKeyJwk, privateKeyPkcs8 });
  const privateKey = await crypto.subtle.importKey(
    'pkcs8',
    privateKeyPkcs8,
    { name: 'ECDSA', namedCurve: 'P-256' },
    false,
    ['sign'],
  );
  return { id, publicKeyJwk, privateKey };
}

function toBase64(bytes: ArrayBuffer): string {
  return btoa(String.fromCharCode(...new Uint8Array(bytes)));
}

function fromBase64(value: string): Uint8Array {
  return Uint8Array.from(atob(value), (character) => character.charCodeAt(0));
}

export async function signBytes(identity: SwarmIdentity, bytes: Uint8Array): Promise<string> {
  const signature = await crypto.subtle.sign(
    { name: 'ECDSA', hash: 'SHA-256' },
    identity.privateKey,
    bytes as BufferSource,
  );
  return toBase64(signature);
}

export async function verifyBytes(
  publicKeyJwk: JsonWebKey,
  bytes: Uint8Array,
  signature: string,
): Promise<boolean> {
  try {
    const publicKey = await crypto.subtle.importKey(
      'jwk',
      publicKeyJwk,
      { name: 'ECDSA', namedCurve: 'P-256' },
      false,
      ['verify'],
    );
    return await crypto.subtle.verify(
      { name: 'ECDSA', hash: 'SHA-256' },
      publicKey,
      fromBase64(signature) as BufferSource,
      bytes as BufferSource,
    );
  } catch {
    return false;
  }
}
