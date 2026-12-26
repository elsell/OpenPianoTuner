import { computed, onBeforeUnmount, shallowRef, watch } from 'vue';

/** What a control shows. While a hand is on it that is the hand's value; otherwise it is always the core's. */
export function useHeld<T>(live: () => T) {
  const own = shallowRef<{ value: T; firm: boolean }>();
  let timer = 0;
  const release = () => { clearTimeout(timer); own.value = undefined; };
  watch(live, () => { if (!own.value?.firm) release(); });
  onBeforeUnmount(release);
  return {
    shown: computed(() => (own.value ? own.value.value : live())),
    /** `firm` until let go. Otherwise the core has a moment to agree. */
    hold(value: T, firm = false) {
      clearTimeout(timer);
      own.value = { value, firm };
      if (!firm) timer = window.setTimeout(release, 400);
    },
  };
}
