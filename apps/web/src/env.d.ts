declare const __VERSION__: string;
declare module 'virtual:icons' {
  import type { IconName } from './generated/contract.ts';
  const icons: Record<IconName | 'close' | 'down', string>;
  export default icons;
}
