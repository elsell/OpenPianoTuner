import { createApp } from 'vue';
import './generated/tokens.css';
import './styles.css';
import { startCore } from './live.ts';
import App from './components/App.vue';
import { wakeAudio } from './device.ts';
import { followTheme } from './drawings.ts';
import { doubt, follow } from './route.ts';
import { keepUpToDate } from './update.ts';

startCore();
follow();
followTheme();
const app = createApp(App);
app.config.errorHandler = e => { console.error(e); doubt(); };
app.mount('#app');

// Sound may start only after a touch or a key, and a strike has to play without another one.
addEventListener('pointerup', wakeAudio, { once: true });
addEventListener('keydown', wakeAudio, { once: true });

if (import.meta.env.PROD && 'serviceWorker' in navigator) void keepUpToDate().catch(console.error);
