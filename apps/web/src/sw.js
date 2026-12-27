// Keeps the whole app on the device. The build fills in the two names below. A new version is fetched in the background and waits:
// it takes over once every window of the app has been closed, or when the only one says that nobody is at work in it (update.ts).
const CACHE = __CACHE__;
const FILES = __FILES__;
const HOME = new URL('./', location.href).pathname;

addEventListener('install', e => e.waitUntil(caches.open(CACHE).then(c => c.addAll(FILES.map(f => new Request(f, { cache: 'reload' }))))));

addEventListener('message', e => {
  if (e.data !== 'takeOver') return;
  e.waitUntil(clients.matchAll({ type: 'window', includeUncontrolled: true }).then(open => (open.length < 2 ? skipWaiting() : undefined)));
});

addEventListener('activate', e => e.waitUntil((async () => {
  for (const name of await caches.keys()) if (/^open(piano)?tuner-/.test(name) && name !== CACHE) await caches.delete(name);
  await clients.claim();
})()));

addEventListener('fetch', e => {
  const { origin, pathname } = new URL(e.request.url);
  if (e.request.method !== 'GET' || origin !== location.origin) return;
  // The sign-in page can live at the same address as the app. Only the app's own page is answered from here.
  if (e.request.mode === 'navigate' && pathname !== HOME && pathname !== `${HOME}index.html`) return;
  e.respondWith((async () => {
    const cache = await caches.open(CACHE);
    const kept = await cache.match(e.request.mode === 'navigate' ? './' : e.request, { ignoreSearch: true });
    return kept ?? fetch(e.request);
  })());
});
