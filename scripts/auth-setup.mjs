#!/usr/bin/env node
// Generate owner login credentials for the Boardmark PWA (PASETO v4.public).
//
//   node scripts/auth-setup.mjs <email> <password>
//       Print .dev.vars lines and the `wrangler pages secret put` commands.
//   node scripts/auth-setup.mjs --key
//       Print only a new PASETO_SECRET_KEY (rotating it revokes all sessions).
//
// The password itself is never stored; only its PBKDF2-SHA256 hash is kept.
import { pbkdf2Sync, randomBytes, timingSafeEqual } from 'node:crypto';

// Keep <= 100,000: Cloudflare Workers rejects higher PBKDF2 iteration counts in production.
const ITERATIONS = 100_000;

if (process.argv.includes('--hash')) {
  // Internal helper: `--hash <password> --salt <b64url>` avoids shell escaping issues.
  const password = process.argv[2] ?? '';
  const salt = Buffer.from(process.argv[4] ?? '', 'base64url');
  process.stdout.write(pbkdf2Sync(password, salt, ITERATIONS, 32, 'sha256').toString('base64url'));
  process.exit(0);
}

const args = process.argv.slice(2).filter((a) => !a.startsWith('--'));

if (process.argv.includes('--key')) {
  console.log(`PASETO_SECRET_KEY=${randomBytes(32).toString('base64url')}`);
  process.exit(0);
}

if (args.length < 2) {
  console.error('Usage: node scripts/auth-setup.mjs <email> <password>');
  console.error('       node scripts/auth-setup.mjs --key');
  process.exit(1);
}

const [emailArg, password] = args;
const email = emailArg.trim().toLowerCase();
if (!email.includes('@')) {
  console.error('Email looks invalid:', emailArg);
  process.exit(1);
}
if (password.length < 8) {
  console.error('Password must have at least 8 characters.');
  process.exit(1);
}

const salt = randomBytes(16);
const hash = pbkdf2Sync(password, salt, ITERATIONS, 32, 'sha256');
const key = randomBytes(32).toString('base64url');
const hashStr = `pbkdf2-sha256$${ITERATIONS}$${salt.toString('base64url')}$${hash.toString('base64url')}`;

// Sanity check the generated hash.
const check = pbkdf2Sync(password, salt, ITERATIONS, 32, 'sha256');
if (!timingSafeEqual(hash, check)) {
  console.error('Hash self-check failed.');
  process.exit(1);
}

console.log('# --- .dev.vars (local only, never commit) ---');
console.log(`OWNER_EMAIL=${email}`);
console.log(`OWNER_PASSWORD_HASH=${hashStr}`);
console.log(`PASETO_SECRET_KEY=${key}`);
console.log('');
console.log('# --- Production (Cloudflare Pages secrets) ---');
console.log('npx wrangler pages secret put OWNER_EMAIL');
console.log('npx wrangler pages secret put OWNER_PASSWORD_HASH');
console.log('npx wrangler pages secret put PASETO_SECRET_KEY');
console.log('');
console.log('# Paste these values when prompted:');
console.log(`# OWNER_EMAIL=${email}`);
console.log(`# OWNER_PASSWORD_HASH=${hashStr}`);
console.log(`# PASETO_SECRET_KEY=${key}`);
