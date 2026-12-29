// Cloudflare Pages Function entry for /api/* — delegates to the shared Worker app.
import app from '../../worker/src/app';

export const onRequest = (context: { request: Request; env: unknown; waitUntil: (p: Promise<unknown>) => void }) => {
  return app.fetch(context.request, context.env as never, {
    waitUntil: context.waitUntil,
    passThroughOnException: () => {},
  } as never);
};
