// Keeps the whole app on the device. The build fills in the two names below. A new version is fetched in the background and waits:
// it takes over only once every window of the app has been closed, so nothing changes under someone's hands.
const CACHE = __CACHE__;
const FILES = __FILES__;

addEventListener('install', e => e.waitUntil(caches.open(CACHE).then(c => c.addAll(FILES.map(f => new Request(f, { cache: 'reload' }))))));

addEventListener('activate', e => e.waitUntil((async () => {
  for (const name of await caches.keys()) if (name.startsWith('opentuner-') && name !== CACHE) await caches.delete(name);
  await clients.claim();
})()));

addEventListener('fetch', e => {
  if (e.request.method !== 'GET' || new URL(e.request.url).origin !== location.origin) return;
  e.respondWith((async () => {
    const cache = await caches.open(CACHE);
    const kept = await cache.match(e.request.mode === 'navigate' ? './' : e.request, { ignoreSearch: true });
    return kept ?? fetch(e.request);
  })());
});
