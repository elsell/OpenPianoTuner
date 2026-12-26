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

export const readAll = async (): Promise<Saved[]> => settled((await database()).transaction('records').objectStore('records').getAll());

/** Browsers run writes in the order they were asked for, so a later save always wins. */
export async function write(changes: Change[]): Promise<void> {
  const t = (await database()).transaction('records', 'readwrite');
  const store = t.objectStore('records');
  for (const c of changes) 'text' in c ? store.put(c) : store.delete(c.key);
  return new Promise((ok, no) => { t.oncomplete = () => ok(); t.onabort = () => no(t.error); });
}
