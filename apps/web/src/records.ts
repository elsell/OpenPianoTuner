// The core's saved things, by key, in this browser's own database.
export type Saved = { key: string; text: string; blob: Uint8Array };
/** Without text, the record goes. */
export type Change = Saved | { key: string };

const settled = <T>(r: IDBRequest<T>) => new Promise<T>((ok, no) => { r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error); });

let opened: Promise<IDBDatabase> | undefined;
function database(): Promise<IDBDatabase> {
  return (opened ??= (() => {
    const r = indexedDB.open('opentuner', 1);
    r.onupgradeneeded = () => r.result.createObjectStore('records', { keyPath: 'key' });
    return settled(r);
  })());
}

/** The pictures of photos stay in the database until one is looked at: hundreds of them would fill the memory. */
export const PICTURES = 'image/';
export async function readAll(): Promise<Saved[]> {
  const store = (await database()).transaction('records').objectStore('records');
  // every key before image/ and every one after: the sign after / is 0
  return (await Promise.all([IDBKeyRange.upperBound(PICTURES, true), IDBKeyRange.lowerBound('image0')].map(keys => settled<Saved[]>(store.getAll(keys))))).flat();
}
export const read = async (key: string): Promise<Saved | undefined> => settled((await database()).transaction('records').objectStore('records').get(key));

/** Browsers run writes in the order they were asked for, so a later save always wins. */
export async function write(changes: Change[]): Promise<void> {
  const t = (await database()).transaction('records', 'readwrite');
  const store = t.objectStore('records');
  for (const c of changes) 'text' in c ? store.put(c) : store.delete(c.key);
  return new Promise((ok, no) => { t.oncomplete = () => ok(); t.onabort = () => no(t.error); });
}
