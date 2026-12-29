// PASETO v4.public (Ed25519) — stateless session tokens for the real web login.
// Spec: https://github.com/paseto-standard/paseto-spec/blob/master/docs/01-Protocol-Versions/Version4.md
// Token layout (v4): "v4.public." + base64url(payload || ed25519_sig_64bytes) [ + "." + base64url(footer) ]
// We never emit a footer. Signature input: PAE([header, payload, footer(empty), implicit_assertion(empty)])
import * as ed from '@noble/ed25519';
import { sha512 } from '@noble/hashes/sha2.js';

ed.hashes.sha512 = sha512;

export const PASETO_HEADER = 'v4.public.';
const encoder = new TextEncoder();
const decoder = new TextDecoder();

export function b64urlEncode(bytes: Uint8Array): string {
  let bin = '';
  for (let i = 0; i < bytes.length; i++) bin += String.fromCharCode(bytes[i]);
  return btoa(bin).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

const B64URL_RE = /^[A-Za-z0-9_-]*$/;

export function b64urlDecode(text: string): Uint8Array {
  if (!B64URL_RE.test(text)) throw new Error('invalid base64url');
  const b64 = text.replace(/-/g, '+').replace(/_/g, '/');
  const pad = b64.length % 4 === 0 ? '' : '='.repeat(4 - (b64.length % 4));
  const bin = atob(b64 + pad);
  const out = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
  return out;
}

function writeLe64(buf: Uint8Array, offset: number, value: number): void {
  let n = BigInt(value);
  for (let i = 0; i < 8; i++) {
    buf[offset + i] = Number(n & 0xffn);
    n >>= 8n;
  }
}

/** Pre-Authentication Encoding from the PASETO spec. */
export function preAuthEncode(pieces: Uint8Array[]): Uint8Array {
  let total = 8;
  for (const p of pieces) total += 8 + p.length;
  const out = new Uint8Array(total);
  let offset = 0;
  writeLe64(out, offset, pieces.length);
  offset += 8;
  for (const p of pieces) {
    writeLe64(out, offset, p.length);
    offset += 8;
    out.set(p, offset);
    offset += p.length;
  }
  return out;
}

/** Decode a base64url 32-byte Ed25519 seed from PASETO_SECRET_KEY. */
export function parsePasetoSecret(secret: string): Uint8Array {
  const seed = b64urlDecode((secret || '').trim());
  if (seed.length !== 32) {
    throw new Error('PASETO_SECRET_KEY must be a base64url-encoded 32-byte Ed25519 seed');
  }
  return seed;
}

/** Public key (base64url) derived from the secret seed — useful for diagnostics. */
export function pasetoPublicKey(secret: string): string {
  return b64urlEncode(ed.getPublicKey(parsePasetoSecret(secret)));
}

export function signPaseto(secret: string, payload: object): string {
  const seed = parsePasetoSecret(secret);
  const m = encoder.encode(JSON.stringify(payload));
  const h = encoder.encode(PASETO_HEADER);
  const empty = new Uint8Array(0);
  const sig = ed.sign(preAuthEncode([h, m, empty, empty]), seed);
  const body = new Uint8Array(m.length + sig.length);
  body.set(m, 0);
  body.set(sig, m.length);
  return `${PASETO_HEADER}${b64urlEncode(body)}`;
}

/** Verify signature and decode the payload. Returns null for any invalid token. */
export function verifyPaseto(secret: string, token: string): Record<string, unknown> | null {
  try {
    if (!token || !token.startsWith(PASETO_HEADER)) return null;
    const parts = token.slice(PASETO_HEADER.length).split('.');
    // Tokens without a footer are one base64url segment; we do not use footers.
    if (parts.length !== 1) return null;
    const body = b64urlDecode(parts[0]);
    if (body.length <= 64) return null;
    const m = body.slice(0, body.length - 64);
    const sig = body.slice(body.length - 64);
    const seed = parsePasetoSecret(secret);
    const pub = ed.getPublicKey(seed);
    const h = encoder.encode(PASETO_HEADER);
    const empty = new Uint8Array(0);
    if (!ed.verify(sig, preAuthEncode([h, m, empty, empty]), pub)) return null;
    const parsed: unknown = JSON.parse(decoder.decode(m));
    if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) return null;
    return parsed as Record<string, unknown>;
  } catch {
    return null;
  }
}
