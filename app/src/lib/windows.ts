// Tabs zwischen Fenstern: In der App sind das Tauri-Fenster, im Browser
// (Entwicklung) Browserfenster derselben Seite.
import { invokeApp, isTauri } from './api';

/** Kennung dieses Fensters. */
export async function windowLabel(): Promise<string> {
  if (isTauri) {
    const { getCurrentWindow } = await import('@tauri-apps/api/window');
    return getCurrentWindow().label;
  }
  let id = sessionStorage.getItem('formavium.window');
  if (!id) {
    id = `browser-${Math.random().toString(36).slice(2, 8)}`;
    sessionStorage.setItem('formavium.window', id);
  }
  return id;
}

export type TabMessage = { kind: 'taken'; tab: string; by: string };

const channel = !isTauri && typeof BroadcastChannel !== 'undefined' ? new BroadcastChannel('formavium-tabs') : null;

/** Allen Fenstern mitteilen, dass ein Fenster einen Tab übernommen hat. */
export async function announce(msg: TabMessage) {
  if (isTauri) {
    const { emit } = await import('@tauri-apps/api/event');
    await emit('formavium-tabs', msg);
  } else {
    channel?.postMessage(msg);
  }
}

export async function listenTabs(handler: (msg: TabMessage) => void): Promise<() => void> {
  if (isTauri) {
    const { listen } = await import('@tauri-apps/api/event');
    return listen<TabMessage>('formavium-tabs', (e) => handler(e.payload));
  }
  const fn = (e: MessageEvent<TabMessage>) => handler(e.data);
  channel?.addEventListener('message', fn);
  return () => channel?.removeEventListener('message', fn);
}

/** Tab in einem neuen Fenster öffnen, an der Stelle, wo er losgelassen wurde. */
export async function openInNewWindow(tab: string, x?: number, y?: number) {
  if (isTauri) {
    await invokeApp('open_window', { tab, x: x ?? null, y: y ?? null });
  } else {
    const features = x !== undefined ? `left=${Math.round(x - 120)},top=${Math.round(y! - 20)},width=1280,height=840` : '';
    window.open(`${location.pathname}?tab=${encodeURIComponent(tab)}`, '_blank', features);
  }
}

/** Dieses Fenster schließen (etwa wenn sein letzter Tab weggezogen wurde). */
export async function closeThisWindow() {
  if (isTauri) {
    const { getCurrentWindow } = await import('@tauri-apps/api/window');
    await getCurrentWindow().destroy();
  } else {
    window.close();
  }
}

/** Ob der Zeiger außerhalb dieses Fensters losgelassen wurde. */
export function outsideWindow(e: DragEvent): boolean {
  const { screenX: x, screenY: y } = e;
  if (x === 0 && y === 0) return false; // manche Umgebungen liefern keine Lage
  return (
    x < window.screenX || y < window.screenY || x > window.screenX + window.outerWidth || y > window.screenY + window.outerHeight
  );
}

export const TAB_TYPE = 'text/plain';
export const TAB_PREFIX = 'formavium-tab:';
