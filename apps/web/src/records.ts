// The core's saved things, by key, in this browser's own database.
export type Saved = { key: string; text: string; blob: Uint8Array };
/** Without text, the record goes. */
export type Change = Saved | { key: string };

// names-ok: what versions before 0.18.0 called their database and their lock
export const OLD = 'opentuner';

const settled = <T>(r: IDBRequest<T>) => new Promise<T>((ok, no) => { r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error); });

let opened: Promise<IDBDatabase> | undefined;
function database(): Promise<IDBDatabase> {
  return (opened ??= (() => {
    const r = indexedDB.open('openpianotuner', 1);
    r.onupgradeneeded = () => r.result.createObjectStore('records', { keyPath: 'key' });
    return settled(r);
  })());
}

/**
 * Brings over what an older version kept in this browser, before anything here is read. Only its own database going empty says that it
 * is done, so a start that was cut short does it all again.
 */
export async function moveIn(): Promise<void> {
  const r = indexedDB.open(OLD);
  r.onupgradeneeded = () => r.transaction!.abort(); // there was none, and none is made
  const old = await settled(r).catch(e => { if (r.error?.name === 'AbortError') return undefined; throw e; });
  if (!old) return;
  if (old.objectStoreNames.contains('records')) {
    const records = (mode: IDBTransactionMode) => old.transaction('records', mode).objectStore('records');
    const keys = await settled(records('readonly').getAllKeys());
    // a few at a time, since years of sound don't fit into the memory
    for (let i = 0; i < keys.length; i += 50) {
      const store = records('readonly');
      await write(await Promise.all(keys.slice(i, i + 50).map(key => settled<Saved>(store.get(key)))));
    }
    await settled(records('readwrite').clear());
  }
  old.close();
  indexedDB.deleteDatabase(OLD);
}

/** Photos and sounds stay in the database until one is asked for: thousands of them would fill the memory. */
export const PICTURES = 'image/';
const SOUNDS = 'sound/';
export async function readAll(): Promise<Saved[]> {
  const store = (await database()).transaction('records').objectStore('records');
  // every key but those two kinds, which end before image0 and sound0: the sign after / is 0
  return (await Promise.all([IDBKeyRange.upperBound(PICTURES, true), IDBKeyRange.bound('image0', SOUNDS, false, true), IDBKeyRange.lowerBound('sound0')].map(keys => settled<Saved[]>(store.getAll(keys))))).flat();
}
export const read = async (key: string): Promise<Saved | undefined> => settled((await database()).transaction('records').objectStore('records').get(key));

/** Browsers run writes in the order they were asked for, so a later save always wins. */
export async function write(changes: Change[]): Promise<void> {
  const t = (await database()).transaction('records', 'readwrite');
  const store = t.objectStore('records');
  for (const c of changes) 'text' in c ? store.put(c) : store.delete(c.key);
  return new Promise((ok, no) => { t.oncomplete = () => ok(); t.onabort = () => no(t.error); });
}
