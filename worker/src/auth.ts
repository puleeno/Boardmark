// Password hashing for the owner login.
// Format: pbkdf2-sha256$<iterations>$<salt_b64url>$<hash_b64url>
// Uses WebCrypto PBKDF2 so it runs in Cloudflare Workers and in Node (scripts/auth-setup.mjs).
import { b64urlDecode, b64urlEncode } from './paseto';

// Cloudflare Workers rejects PBKDF2 with more than 100,000 iterations in production
// ("Pbkdf2 failed: iteration counts above 100000 are not supported").
export const PBKDF2_ITERATIONS = 100_000;
const WORKERS_MAX_PBKDF2_ITERATIONS = 100_000;
const encoder = new TextEncoder();

async function derivePassword(password: string, salt: Uint8Array, iterations: number): Promise<Uint8Array> {
  const key = await crypto.subtle.importKey('raw', encoder.encode(password), 'PBKDF2', false, [
    'deriveBits',
  ]);
  const bits = await crypto.subtle.deriveBits(
    { name: 'PBKDF2', hash: 'SHA-256', salt: salt as unknown as BufferSource, iterations },
    key,
    256
  );
  return new Uint8Array(bits);
}

export async function hashPassword(
  password: string,
  iterations: number = PBKDF2_ITERATIONS
): Promise<string> {
  const salt = crypto.getRandomValues(new Uint8Array(16));
  const hash = await derivePassword(password, salt, iterations);
  return `pbkdf2-sha256$${iterations}$${b64urlEncode(salt)}$${b64urlEncode(hash)}`;
}

function timingSafeEqualBytes(a: Uint8Array, b: Uint8Array): boolean {
  if (a.length !== b.length) return false;
  let diff = 0;
  for (let i = 0; i < a.length; i++) diff |= a[i] ^ b[i];
  return diff === 0;
}

export async function verifyPassword(password: string, stored: string): Promise<boolean> {
  try {
    const parts = (stored || '').trim().split('$');
    if (parts.length !== 4 || parts[0] !== 'pbkdf2-sha256') return false;
    const iterations = Number(parts[1]);
    if (
      !Number.isInteger(iterations) ||
      iterations < 1000 ||
      iterations > WORKERS_MAX_PBKDF2_ITERATIONS
    )
      return false;
    const salt = b64urlDecode(parts[2]);
    const expected = b64urlDecode(parts[3]);
    if (expected.length !== 32) return false;
    const actual = await derivePassword(password, salt, iterations);
    return timingSafeEqualBytes(actual, expected);
  } catch {
    return false;
  }
}
