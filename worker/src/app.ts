import { Hono } from 'hono';
import { deleteCookie, setCookie } from 'hono/cookie';
import { decryptField, encryptField } from './crypto';
import { loadFromTurso, saveToTurso, type WorkspaceData } from './sync';
import { aiSearch, updateAiIndex } from './ai';
import { signPaseto, verifyPaseto } from './paseto';
import { hashPassword, verifyPassword } from './auth';

export interface Env {
  KV: KVNamespace;
  FILES: R2Bucket;
  AI_SEARCH?: any;
  TURSO_DATABASE_URL?: string;
  TURSO_AUTH_TOKEN?: string;
  BOARDMARK_SECRET_SALT?: string;
  BOARDMARK_CATBOX_USERHASH?: string;
  // Real login (PASETO v4.public): owner account + Ed25519 signing key.
  OWNER_EMAIL?: string;
  OWNER_PASSWORD_HASH?: string;
  PASETO_SECRET_KEY?: string;
}

interface SessionClaims {
  iss: string;
  sub: string;
  // PASETO registered claims use RFC 3339 date-time strings.
  iat: string;
  exp: string;
  jti: string;
}

const TOKEN_ISSUER = 'boardmark';
const MAX_LOGIN_FAILURES = 10;
const LOGIN_FAILURE_TTL = 15 * 60; // seconds
const MIN_PASSWORD_LENGTH = 8;
const OWNER_AUTH_KEY = 'auth:owner:v1';

interface OwnerAuth {
  email: string;
  passwordHash: string;
  /** Tokens issued before this time (ms) are rejected (set on password change). */
  epoch: number;
}

const SESSION_COOKIE = 'bm_session';
const SESSION_TTL = 60 * 60 * 24 * 30; // 30 days
const CATBOX_API = 'https://catbox.moe/user/api.php';
const MAX_CATBOX_BYTES = 50 * 1024 * 1024;
const MAX_R2_BYTES = 25 * 1024 * 1024;

type Ctx = { Bindings: Env };

const app = new Hono<Ctx>();

function jsonError(message: string, status = 400) {
  return new Response(JSON.stringify({ error: message }), {
    status,
    headers: { 'content-type': 'application/json; charset=utf-8' },
  });
}

function randomToken(): string {
  const bytes = crypto.getRandomValues(new Uint8Array(32));
  let bin = '';
  for (let i = 0; i < bytes.length; i++) bin += String.fromCharCode(bytes[i]);
  return btoa(bin).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

function isHttps(url: string): boolean {
  return url.startsWith('https://');
}

function safeStrEqual(a: string, b: string): boolean {
  if (a.length !== b.length) return false;
  let diff = 0;
  for (let i = 0; i < a.length; i++) diff |= a.charCodeAt(i) ^ b.charCodeAt(i);
  return diff === 0;
}

/**
 * Current owner credentials: KV overrides (after change email/password in Account settings)
 * with the OWNER_EMAIL / OWNER_PASSWORD_HASH secrets as fallback.
 */
async function getOwnerAuth(env: Env): Promise<OwnerAuth> {
  let stored: Partial<OwnerAuth> | null = null;
  try {
    const raw = await env.KV.get(OWNER_AUTH_KEY);
    if (raw) stored = JSON.parse(raw) as Partial<OwnerAuth>;
  } catch {
    stored = null;
  }
  const email = String(stored?.email || env.OWNER_EMAIL || '').trim().toLowerCase();
  const passwordHash = String(stored?.passwordHash || env.OWNER_PASSWORD_HASH || '').trim();
  const epoch =
    typeof stored?.epoch === 'number' && Number.isFinite(stored.epoch) ? stored.epoch : 0;
  return { email, passwordHash, epoch };
}

async function saveOwnerAuth(env: Env, next: OwnerAuth): Promise<void> {
  await env.KV.put(OWNER_AUTH_KEY, JSON.stringify(next));
}

function issueSession(c: any, secret: string, email: string, notBeforeMs = 0) {
  const now = Math.max(Date.now(), notBeforeMs);
  const claims: SessionClaims = {
    iss: TOKEN_ISSUER,
    sub: email,
    iat: new Date(now).toISOString(),
    exp: new Date(now + SESSION_TTL * 1000).toISOString(),
    jti: randomToken(),
  };
  const token = signPaseto(secret, claims);
  setCookie(c, SESSION_COOKIE, token, {
    path: '/',
    httpOnly: true,
    sameSite: 'Lax',
    secure: isHttps(c.req.url),
    maxAge: SESSION_TTL,
  });
  return claims;
}

/**
 * Verify the PASETO session cookie. Checks the signature and that the token belongs to
 * the current owner email and was issued after the last password change.
 */
async function getSession(env: Env, request: Request): Promise<SessionClaims | null> {
  const token = getCookieWithHeader(request, SESSION_COOKIE);
  if (!token) return null;
  const secret = (env.PASETO_SECRET_KEY || '').trim();
  if (!secret) return null;
  const payload = verifyPaseto(secret, token);
  if (!payload) return null;
  if (payload.iss !== TOKEN_ISSUER) return null;
  if (typeof payload.sub !== 'string' || payload.sub.length === 0) return null;
  if (typeof payload.iat !== 'string' || typeof payload.exp !== 'string') return null;
  if (typeof payload.jti !== 'string' || payload.jti.length === 0) return null;
  const iatMs = Date.parse(payload.iat);
  const expMs = Date.parse(payload.exp);
  if (!Number.isFinite(iatMs) || !Number.isFinite(expMs)) return null;
  if (expMs <= Date.now()) return null;
  const owner = await getOwnerAuth(env);
  if (!owner.email || payload.sub.trim().toLowerCase() !== owner.email) return null;
  if (owner.epoch > 0 && iatMs < owner.epoch) return null;
  return payload as unknown as SessionClaims;
}

function getCookieWithHeader(request: Request, name: string): string | null {
  const header = request.headers.get('cookie') || '';
  for (const part of header.split(';')) {
    const idx = part.indexOf('=');
    if (idx < 0) continue;
    if (part.slice(0, idx).trim() === name) {
      return decodeURIComponent(part.slice(idx + 1).trim());
    }
  }
  return null;
}

async function requireAuth(c: any): Promise<Response | null> {
  const token = await getSession(c.env, c.req.raw);
  if (!token) return jsonError('Unauthorized', 401);
  return null;
}

function scheduleAiIndex(c: any, env: Env, data: WorkspaceData | null) {
  if (!data || !env.AI_SEARCH) return;
  const task = updateAiIndex(env, data).catch(() => false);
  try {
    c.executionCtx.waitUntil(task);
  } catch {
    // No execution context (tests) — ignore, promise still runs.
  }
}

app.get('/api/health', (c) =>
  c.json({ ok: true, time: Math.floor(Date.now() / 1000), aiSearch: Boolean(c.env.AI_SEARCH) })
);

// ---------------- Auth ----------------

app.get('/api/auth/me', async (c) => {
  const session = await getSession(c.env, c.req.raw);
  if (!session) return c.json({ authenticated: false }, 401);
  return c.json({ authenticated: true, email: session.sub, exp: session.exp });
});

app.post('/api/auth/login', async (c) => {
  const owner = await getOwnerAuth(c.env);
  const ownerEmail = owner.email;
  const passwordHash = owner.passwordHash;
  const secret = (c.env.PASETO_SECRET_KEY || '').trim();
  if (!ownerEmail || !passwordHash || !secret) {
    return jsonError(
      'Server is not configured: set OWNER_EMAIL, OWNER_PASSWORD_HASH and PASETO_SECRET_KEY secrets.',
      503
    );
  }
  let body: any;
  try {
    body = await c.req.json();
  } catch {
    return jsonError('Invalid request body');
  }
  const email = typeof body?.email === 'string' ? body.email.trim().toLowerCase() : '';
  const password = typeof body?.password === 'string' ? body.password : '';

  // Best-effort brute-force throttle per client IP (KV, 15 minutes window).
  const ip = c.req.header('cf-connecting-ip') || 'local';
  const failKey = `login_fail:${ip}`;
  try {
    const fails = Number((await c.env.KV.get(failKey)) || '0');
    if (fails >= MAX_LOGIN_FAILURES) {
      return new Response(JSON.stringify({ error: 'Too many failed attempts. Try again in 15 minutes.' }), {
        status: 429,
        headers: {
          'content-type': 'application/json; charset=utf-8',
          'retry-after': String(LOGIN_FAILURE_TTL),
        },
      });
    }
  } catch {
    // KV unavailable: skip throttle.
  }

  // Always run the password derivation so timing does not reveal which field was wrong.
  const passwordOk = await verifyPassword(password, passwordHash);
  const emailOk = email.length > 0 && safeStrEqual(email, ownerEmail);
  if (!passwordOk || !emailOk) {
    try {
      const fails = Number((await c.env.KV.get(failKey)) || '0');
      await c.env.KV.put(failKey, String(fails + 1), { expirationTtl: LOGIN_FAILURE_TTL });
    } catch {
      // ignore
    }
    return jsonError('Invalid email or password', 401);
  }
  try {
    await c.env.KV.delete(failKey);
  } catch {
    // ignore
  }

  const claims = issueSession(c, secret, ownerEmail, owner.epoch);
  return c.json({ ok: true, email: ownerEmail, exp: claims.exp });
});

app.post('/api/auth/change-email', async (c) => {
  const session = await getSession(c.env, c.req.raw);
  if (!session) return jsonError('Unauthorized', 401);
  const secret = (c.env.PASETO_SECRET_KEY || '').trim();
  if (!secret) return jsonError('Server is not configured: set PASETO_SECRET_KEY secrets.', 503);
  let body: any;
  try {
    body = await c.req.json();
  } catch {
    return jsonError('Invalid request body');
  }
  const currentPassword = typeof body?.currentPassword === 'string' ? body.currentPassword : '';
  const newEmail = typeof body?.newEmail === 'string' ? body.newEmail.trim().toLowerCase() : '';
  if (newEmail.length > 254 || !/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(newEmail)) {
    return jsonError('Invalid email address');
  }
  const owner = await getOwnerAuth(c.env);
  if (!owner.email || !owner.passwordHash) {
    return jsonError('Server is not configured: set OWNER_EMAIL and OWNER_PASSWORD_HASH secrets.', 503);
  }
  const passwordOk = await verifyPassword(currentPassword, owner.passwordHash);
  if (!passwordOk) return jsonError('Current password is incorrect');
  if (newEmail !== owner.email) {
    try {
      await saveOwnerAuth(c.env, { ...owner, email: newEmail });
    } catch {
      return jsonError('Could not save the new email. Try again.', 500);
    }
  }
  // Re-issue the session for the new email; tokens for the old email stop working.
  const claims = issueSession(c, secret, newEmail, owner.epoch);
  return c.json({ ok: true, email: newEmail, exp: claims.exp });
});

app.post('/api/auth/change-password', async (c) => {
  const session = await getSession(c.env, c.req.raw);
  if (!session) return jsonError('Unauthorized', 401);
  const secret = (c.env.PASETO_SECRET_KEY || '').trim();
  if (!secret) return jsonError('Server is not configured: set PASETO_SECRET_KEY secrets.', 503);
  let body: any;
  try {
    body = await c.req.json();
  } catch {
    return jsonError('Invalid request body');
  }
  const currentPassword = typeof body?.currentPassword === 'string' ? body.currentPassword : '';
  const newPassword = typeof body?.newPassword === 'string' ? body.newPassword : '';
  if (newPassword.length < MIN_PASSWORD_LENGTH) {
    return jsonError(`New password must have at least ${MIN_PASSWORD_LENGTH} characters.`);
  }
  if (newPassword.length > 256) return jsonError('New password is too long');
  const owner = await getOwnerAuth(c.env);
  if (!owner.email || !owner.passwordHash) {
    return jsonError('Server is not configured: set OWNER_EMAIL and OWNER_PASSWORD_HASH secrets.', 503);
  }
  const passwordOk = await verifyPassword(currentPassword, owner.passwordHash);
  if (!passwordOk) return jsonError('Current password is incorrect');
  const passwordHash = await hashPassword(newPassword);
  // Reject every token issued before now (signs out other devices), then issue a fresh one.
  const epoch = Date.now();
  try {
    await saveOwnerAuth(c.env, { email: owner.email, passwordHash, epoch });
  } catch {
    return jsonError('Could not save the new password. Try again.', 500);
  }
  const claims = issueSession(c, secret, owner.email, epoch);
  return c.json({ ok: true, email: owner.email, exp: claims.exp });
});

app.post('/api/auth/logout', async (c) => {
  // Stateless PASETO: clear the cookie. To revoke all tokens at once, rotate PASETO_SECRET_KEY.
  deleteCookie(c, SESSION_COOKIE, {
    path: '/',
    httpOnly: true,
    sameSite: 'Lax',
    secure: isHttps(c.req.url),
  });
  return c.json({ ok: true });
});

// ---------------- Sync (Turso) ----------------

app.post('/api/sync/load', async (c) => {
  const unauthorized = await requireAuth(c);
  if (unauthorized) return unauthorized;
  let body: any;
  try {
    body = await c.req.json();
  } catch {
    return jsonError('Invalid request body');
  }
  try {
    const local = (body?.local ?? null) as WorkspaceData | null;
    const baseline = (body?.baseline ?? null) as WorkspaceData | null;
    const localMtime = typeof body?.localMtime === 'number' ? body.localMtime : null;
    const result = await loadFromTurso(
      {
        TURSO_DATABASE_URL: c.env.TURSO_DATABASE_URL,
        TURSO_AUTH_TOKEN: c.env.TURSO_AUTH_TOKEN,
      },
      local,
      baseline,
      localMtime
    );
    scheduleAiIndex(c, c.env, result.data);
    return c.json(result);
  } catch (e) {
    return jsonError(String((e as Error)?.message || e), 502);
  }
});

app.post('/api/sync/save', async (c) => {
  const unauthorized = await requireAuth(c);
  if (unauthorized) return unauthorized;
  let body: any;
  try {
    body = await c.req.json();
  } catch {
    return jsonError('Invalid request body');
  }
  if (!body?.data || typeof body.data !== 'object') return jsonError('Missing workspace data');
  try {
    const result = await saveToTurso(
      {
        TURSO_DATABASE_URL: c.env.TURSO_DATABASE_URL,
        TURSO_AUTH_TOKEN: c.env.TURSO_AUTH_TOKEN,
      },
      body.data as WorkspaceData,
      (body.baseline ?? null) as WorkspaceData | null
    );
    scheduleAiIndex(c, c.env, result.data);
    return c.json({ report: result.report });
  } catch (e) {
    return jsonError(String((e as Error)?.message || e), 502);
  }
});

// ---------------- Crypto (account secrets) ----------------

app.post('/api/crypto/encrypt', async (c) => {
  const unauthorized = await requireAuth(c);
  if (unauthorized) return unauthorized;
  let body: any;
  try {
    body = await c.req.json();
  } catch {
    return jsonError('Invalid request body');
  }
  const values = body?.values;
  if (!values || typeof values !== 'object') return jsonError('Missing values');
  const out: Record<string, string> = {};
  for (const [k, v] of Object.entries(values)) {
    out[k] = await encryptField(c.env, typeof v === 'string' ? v : '');
  }
  return c.json({ values: out });
});

app.post('/api/crypto/decrypt', async (c) => {
  const unauthorized = await requireAuth(c);
  if (unauthorized) return unauthorized;
  let body: any;
  try {
    body = await c.req.json();
  } catch {
    return jsonError('Invalid request body');
  }
  const values = body?.values;
  if (!values || typeof values !== 'object') return jsonError('Missing values');
  const out: Record<string, string | null> = {};
  for (const [k, v] of Object.entries(values)) {
    out[k] = await decryptField(c.env, typeof v === 'string' ? v : '');
  }
  return c.json({ values: out });
});

// ---------------- Attachments ----------------

app.post('/api/attachments/catbox', async (c) => {
  const unauthorized = await requireAuth(c);
  if (unauthorized) return unauthorized;
  let form: FormData;
  try {
    form = await c.req.formData();
  } catch {
    return jsonError('Invalid multipart form');
  }
  const entry = form.get('file');
  if (!entry || typeof entry === 'string') return jsonError('Missing file');
  const file = entry as File;
  if (file.size === 0) return jsonError('File is empty');
  if (file.size > MAX_CATBOX_BYTES) return jsonError('File is larger than 50 MB');
  const ownerId = String(form.get('owner_id') || 'local_user');
  const fileName = file.name || 'upload.bin';
  const mimeType = file.type || 'application/octet-stream';

  const fd = new FormData();
  fd.append('reqtype', 'fileupload');
  fd.append('fileToUpload', new File([await file.arrayBuffer()], fileName, { type: mimeType }));
  const userhash = (c.env.BOARDMARK_CATBOX_USERHASH || '').trim();
  if (userhash) fd.append('userhash', userhash);

  let resp: Response;
  try {
    resp = await fetch(CATBOX_API, {
      method: 'POST',
      body: fd,
      headers: { 'User-Agent': 'Boardmark/0.1.0 (web)' },
    });
  } catch (e) {
    return jsonError(`Upload request failed: ${String(e)}`, 502);
  }
  const text = (await resp.text()).trim();
  if (text.startsWith('http://') || text.startsWith('https://')) {
    const now = Math.floor(Date.now() / 1000);
    return c.json({
      id: crypto.randomUUID(),
      owner_id: ownerId,
      url: text,
      file_name: fileName,
      mime_type: mimeType,
      size: file.size,
      created_at: now,
      updated_at: now,
    });
  }
  return jsonError(`Catbox returned ${resp.status}: ${text || 'empty response'}`, 502);
});

app.post('/api/files', async (c) => {
  const unauthorized = await requireAuth(c);
  if (unauthorized) return unauthorized;
  let form: FormData;
  try {
    form = await c.req.formData();
  } catch {
    return jsonError('Invalid multipart form');
  }
  const entry = form.get('file');
  if (!entry || typeof entry === 'string') return jsonError('Missing file');
  const file = entry as File;
  if (file.size === 0) return jsonError('File is empty');
  if (file.size > MAX_R2_BYTES) return jsonError('File is larger than 25 MB');
  const ownerId = String(form.get('owner_id') || 'local_user');
  const fileName = (file.name || 'upload.bin').replace(/[\\/]/g, '_');
  const mimeType = file.type || 'application/octet-stream';
  const key = `f/${crypto.randomUUID()}`;
  try {
    await c.env.FILES.put(key, await file.arrayBuffer(), {
      httpMetadata: { contentType: mimeType },
      customMetadata: { fileName },
    });
  } catch (e) {
    return jsonError(`Storage error: ${String(e)}`, 500);
  }
  const meta = {
    id: key,
    file_name: fileName,
    mime_type: mimeType,
    size: file.size,
    created_at: Math.floor(Date.now() / 1000),
  };
  try {
    await c.env.KV.put(`file:${key}`, JSON.stringify(meta));
  } catch {
    // Metadata is optional for serving.
  }
  const now = Math.floor(Date.now() / 1000);
  const origin = new URL(c.req.url).origin;
  return c.json({
    id: crypto.randomUUID(),
    owner_id: ownerId,
    url: `${origin}/api/files/${key}`,
    file_name: fileName,
    mime_type: mimeType,
    size: file.size,
    created_at: now,
    updated_at: now,
  });
});

function fileKeyFromRequest(url: string): string | null {
  const path = new URL(url).pathname;
  const prefix = '/api/files/';
  if (!path.startsWith(prefix)) return null;
  const key = decodeURIComponent(path.slice(prefix.length));
  if (!key.startsWith('f/') || key.includes('..')) return null;
  return key;
}

app.on(['GET', 'HEAD'], '/api/files/*', async (c) => {
  const key = fileKeyFromRequest(c.req.url);
  if (!key) return jsonError('Not found', 404);
  let obj: R2ObjectBody | null;
  try {
    obj = await c.env.FILES.get(key);
  } catch {
    return jsonError('Storage error', 500);
  }
  if (!obj) return jsonError('Not found', 404);
  const contentType = obj.httpMetadata?.contentType || 'application/octet-stream';
  const fileName = obj.customMetadata?.fileName || 'file';
  const headers = new Headers();
  headers.set('content-type', contentType);
  headers.set('cache-control', 'public, max-age=31536000, immutable');
  headers.set('etag', obj.httpEtag);
  headers.set('x-content-type-options', 'nosniff');
  const isImage = /^image\/(png|jpe?g|gif|webp|bmp|avif|svg\+xml|x-icon|tiff)$/i.test(contentType);
  const inlineName = fileName.replace(/["\r\n]/g, '_');
  headers.set(
    'content-disposition',
    `${isImage ? 'inline' : 'attachment'}; filename="${inlineName}"`
  );
  if (c.req.method === 'HEAD') return new Response(null, { status: 200, headers });
  return new Response(obj.body as unknown as ReadableStream, { status: 200, headers });
});

app.delete('/api/files/*', async (c) => {
  const unauthorized = await requireAuth(c);
  if (unauthorized) return unauthorized;
  const key = fileKeyFromRequest(c.req.url);
  if (!key) return jsonError('Not found', 404);
  try {
    await c.env.FILES.delete(key);
    await c.env.KV.delete(`file:${key}`);
  } catch (e) {
    return jsonError(String(e), 500);
  }
  return c.json({ ok: true });
});

// ---------------- Cloudflare AI Search ----------------

app.get('/api/search/ai', async (c) => {
  const unauthorized = await requireAuth(c);
  if (unauthorized) return unauthorized;
  const q = (c.req.query('q') || '').trim();
  if (!q) return c.json({ available: Boolean(c.env.AI_SEARCH), results: null });
  const result = await aiSearch(c.env, q);
  return c.json(result);
});

app.notFound((c) => {
  if (c.req.path.startsWith('/api/')) return jsonError('Not found', 404);
  return c.text('Not found', 404);
});

app.onError((err, c) => {
  console.error('[boardmark-api]', err);
  return jsonError(String(err?.message || err), 500);
});

export default app;
