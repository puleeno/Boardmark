// AES-256-GCM compatible with the desktop app's crypto.rs:
//   key = SHA-256(BOARDMARK_SECRET_SALT)
//   format: "v1.<nonce_b64(12 bytes)>.<ciphertext+tag_b64>"
// Empty input stays empty.

const DEV_FALLBACK_SALT = 'boardmark-dev-salt-change-me';
const encoder = new TextEncoder();

function toBase64(bytes: Uint8Array): string {
  let bin = '';
  for (let i = 0; i < bytes.length; i++) bin += String.fromCharCode(bytes[i]);
  return btoa(bin);
}

function fromBase64(b64: string): Uint8Array {
  const bin = atob(b64);
  const out = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
  return out;
}

async function deriveKey(salt: string): Promise<CryptoKey> {
  const digest = await crypto.subtle.digest('SHA-256', encoder.encode(salt));
  return crypto.subtle.importKey('raw', digest, { name: 'AES-GCM' }, false, [
    'encrypt',
    'decrypt',
  ]);
}

function saltOf(env: { BOARDMARK_SECRET_SALT?: string }): string {
  const s = (env.BOARDMARK_SECRET_SALT || '').trim();
  return s || DEV_FALLBACK_SALT;
}

export async function encryptField(
  env: { BOARDMARK_SECRET_SALT?: string },
  plain: string
): Promise<string> {
  if (!plain) return '';
  const key = await deriveKey(saltOf(env));
  const nonce = crypto.getRandomValues(new Uint8Array(12));
  const ct = new Uint8Array(
    await crypto.subtle.encrypt({ name: 'AES-GCM', iv: nonce }, key, encoder.encode(plain))
  );
  return `v1.${toBase64(nonce)}.${toBase64(ct)}`;
}

export async function decryptField(
  env: { BOARDMARK_SECRET_SALT?: string },
  blob: string
): Promise<string | null> {
  const trimmed = (blob || '').trim();
  if (!trimmed) return '';
  try {
    const parts = trimmed.split('.');
    if (parts.length !== 3 || parts[0] !== 'v1') return null;
    const nonce = fromBase64(parts[1]);
    const ct = fromBase64(parts[2]);
    if (nonce.length !== 12) return null;
    const key = await deriveKey(saltOf(env));
    const plain = await crypto.subtle.decrypt({ name: 'AES-GCM', iv: nonce }, key, ct);
    return new TextDecoder().decode(plain);
  } catch {
    return null;
  }
}

export async function sha256Hex(input: string): Promise<string> {
  const digest = await crypto.subtle.digest('SHA-256', encoder.encode(input));
  return Array.from(new Uint8Array(digest))
    .map((b) => b.toString(16).padStart(2, '0'))
    .join('');
}

/** Constant-time-ish comparison for equal-length hex digests. */
export function safeEqual(a: string, b: string): boolean {
  if (a.length !== b.length) return false;
  let diff = 0;
  for (let i = 0; i < a.length; i++) diff |= a.charCodeAt(i) ^ b.charCodeAt(i);
  return diff === 0;
}
