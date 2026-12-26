import { createApp } from 'vue';
import './generated/tokens.css';
import './styles.css';
import { startCore } from './live.ts';
import App from './components/App.vue';
import { wakeAudio } from './device.ts';
import { followTheme } from './drawings.ts';
import { follow } from './route.ts';

startCore();
follow();
followTheme();
createApp(App).mount('#app');

// Sound may start only after a touch or a key, and a strike has to play without another one.
addEventListener('pointerup', wakeAudio, { once: true });
addEventListener('keydown', wakeAudio, { once: true });

if (import.meta.env.PROD && 'serviceWorker' in navigator) void navigator.serviceWorker.register('./sw.js').catch(console.error);
