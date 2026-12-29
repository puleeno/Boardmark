import { Hono } from 'hono';
import { deleteCookie, getCookie, setCookie } from 'hono/cookie';
import { decryptField, encryptField, safeEqual, sha256Hex } from './crypto';
import { loadFromTurso, saveToTurso, type WorkspaceData } from './sync';
import { aiSearch, updateAiIndex } from './ai';

export interface Env {
  KV: KVNamespace;
  FILES: R2Bucket;
  AI_SEARCH?: any;
  TURSO_DATABASE_URL?: string;
  TURSO_AUTH_TOKEN?: string;
  BOARDMARK_SECRET_SALT?: string;
  BOARDMARK_CATBOX_USERHASH?: string;
  APP_PASSWORD?: string;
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

async function getSession(env: Env, request: Request): Promise<string | null> {
  const token = getCookieWithHeader(request, SESSION_COOKIE);
  if (!token) return null;
  try {
    const val = await env.KV.get(`session:${token}`);
    return val ? token : null;
  } catch {
    return null;
  }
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
  const token = await getSession(c.env, c.req.raw);
  if (!token) return c.json({ authenticated: false }, 401);
  return c.json({ authenticated: true });
});

app.post('/api/auth/login', async (c) => {
  const configured = (c.env.APP_PASSWORD || '').trim();
  if (!configured) {
    return jsonError('Server is not configured: set the APP_PASSWORD secret.', 503);
  }
  let body: any;
  try {
    body = await c.req.json();
  } catch {
    return jsonError('Invalid request body');
  }
  const password = typeof body?.password === 'string' ? body.password : '';
  const [a, b] = await Promise.all([sha256Hex(password), sha256Hex(configured)]);
  if (!safeEqual(a, b)) return jsonError('Wrong passcode', 401);
  const token = randomToken();
  await c.env.KV.put(`session:${token}`, JSON.stringify({ createdAt: Date.now() }), {
    expirationTtl: SESSION_TTL,
  });
  const secure = isHttps(c.req.url);
  setCookie(c, SESSION_COOKIE, token, {
    path: '/',
    httpOnly: true,
    sameSite: 'Lax',
    secure,
    maxAge: SESSION_TTL,
  });
  return c.json({ ok: true });
});

app.post('/api/auth/logout', async (c) => {
  const token = getCookieWithHeader(c.req.raw, SESSION_COOKIE);
  if (token) {
    try {
      await c.env.KV.delete(`session:${token}`);
    } catch {
      // ignore
    }
  }
  deleteCookie(c, SESSION_COOKIE, { path: '/' });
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
  const file = form.get('file');
  if (!(file instanceof File)) return jsonError('Missing file');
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
  const file = form.get('file');
  if (!(file instanceof File)) return jsonError('Missing file');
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
