// Signing in happens on the server's own page, in this same tab. The app starts afresh when the person comes back.

/** The app's own address, where the sign-in page sends the person back to. */
export const home = new URL('./', location.href).href;

/** Goes to the sign-in page, and remembers which screen was open. */
export function signIn(page: string) {
  sessionStorage.setItem('signIn', location.hash);
  location.assign(page);
}

/** The address we came back to, for the core. The address bar gets the screen we left from, without the code. */
export const cameBack = (() => {
  if (!new URLSearchParams(location.search).has('state')) return undefined;
  const address = location.href;
  history.replaceState(null, '', location.pathname + (sessionStorage.getItem('signIn') ?? ''));
  sessionStorage.removeItem('signIn');
  return address;
})();
