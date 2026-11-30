<script lang="ts">
  // Ein Fenster: Tab-Leiste und die Dokumentansicht des aktiven Tabs. Jeder
  // Tab hat im Kern eine eigene Sitzung; die Ansicht wird beim Wechsel neu
  // aufgebaut und lädt Dokument und Vorschau aus dieser Sitzung.
  import { onDestroy, onMount } from 'svelte';
  import App from './App.svelte';
  import TabBar from './lib/TabBar.svelte';
  import { callTab, isTauri, setActiveTab } from './lib/api';
  import { confirmDialog } from './lib/dialogs.svelte';
  import { clearResources } from './lib/resources';
  import { isAlreadyOpen, type OpenResult, type ShellApi, type TabInfo, type TabSummary } from './lib/shell';
  import { notify } from './lib/toast.svelte';
  import { startAutoUpdate } from './lib/updates.svelte';
  import { announce, closeThisWindow, listenTabs, openInNewWindow, windowLabel } from './lib/windows';

  let tabs = $state<TabInfo[]>([]);
  let active = $state('');
  let label = '';
  let unlisten: (() => void)[] = [];

  const STORE = 'formavium.tabs';

  function remember() {
    try {
      sessionStorage.setItem(STORE, JSON.stringify({ tabs: tabs.map((t) => t.id), active }));
    } catch {
      /* ohne Speicher gehen die Tabs beim Neuladen verloren */
    }
  }

  async function summaries(): Promise<TabSummary[]> {
    return (await callTab<TabSummary[]>('', 'tabs').catch(() => [])) ?? [];
  }

  function info(s: TabSummary | undefined, id: string): TabInfo {
    return { id, title: s?.title ?? null, dirty: s?.dirty ?? false, path: s?.path ?? null };
  }

  async function createTab(): Promise<string> {
    return (await callTab<{ tab: string }>('', 'tab_new')).tab;
  }

  function activate(id: string) {
    if (id === active) return;
    setActiveTab(id);
    clearResources();
    active = id;
    remember();
  }

  async function newTab() {
    const id = await createTab();
    const at = tabs.findIndex((t) => t.id === active) + 1;
    tabs.splice(at, 0, info(undefined, id));
    activate(id);
  }

  /** Tab entfernen; die Sitzung nur schließen, wenn er nicht weiterwandert. */
  async function dropTab(id: string, closeSession: boolean) {
    const i = tabs.findIndex((t) => t.id === id);
    if (i < 0) return;
    if (closeSession) await callTab(id, 'tab_close').catch(() => undefined);
    tabs.splice(i, 1);
    if (!tabs.length) {
      // Letzter Tab weg: Ein abgegebener Tab schließt das Fenster (außer im
      // Hauptfenster), ein geschlossener lässt einen leeren Tab zurück.
      if (!closeSession && label !== 'main' && isTauri) {
        await closeThisWindow();
        return;
      }
      const fresh = await createTab();
      tabs.push(info(undefined, fresh));
      activate(fresh);
    } else if (id === active) {
      activate(tabs[Math.min(i, tabs.length - 1)].id);
    }
    remember();
  }

  async function closeTab(id = active) {
    const s = (await summaries()).find((x) => x.tab === id);
    if (s?.dirty) {
      const ok = await confirmDialog({
        title: 'Ungespeicherte Änderungen',
        message: `„${s.title}“ wurde geändert und noch nicht gespeichert.`,
        okLabel: 'Verwerfen und schließen',
        cancelLabel: 'Zurück zum Dokument',
        danger: true,
      });
      if (!ok) return;
    }
    await dropTab(id, true);
  }

  function showTab(id: string): boolean {
    if (!tabs.some((t) => t.id === id)) return false;
    activate(id);
    return true;
  }

  async function inNewTab(job: (tab: string) => Promise<OpenResult>): Promise<boolean> {
    const id = await createTab();
    let result: OpenResult;
    try {
      result = await job(id);
    } catch (e) {
      notify('error', e instanceof Error ? e.message : String(e));
      result = undefined;
    }
    if (!result || isAlreadyOpen(result)) {
      await callTab(id, 'tab_close').catch(() => undefined);
      if (isAlreadyOpen(result) && !showTab(result.already_open)) {
        notify('info', 'Dieses Dokument ist in einem anderen Fenster geöffnet.');
      }
      return false;
    }
    const at = tabs.findIndex((t) => t.id === active) + 1;
    tabs.splice(at, 0, { id, title: result.title, dirty: result.dirty, path: result.path });
    activate(id);
    return true;
  }

  function cycle(step: 1 | -1) {
    const i = tabs.findIndex((t) => t.id === active);
    if (tabs.length > 1) activate(tabs[(i + step + tabs.length) % tabs.length].id);
  }

  function move(id: string, to: number) {
    const from = tabs.findIndex((t) => t.id === id);
    if (from < 0) return;
    const [t] = tabs.splice(from, 1);
    tabs.splice(to > from ? to - 1 : to, 0, t);
    remember();
  }

  /** Tab aus einem anderen Fenster übernehmen. */
  async function adopt(id: string, at: number) {
    const s = (await summaries()).find((x) => x.tab === id);
    if (!s) return;
    tabs.splice(at, 0, info(s, id));
    activate(id);
    await announce({ kind: 'taken', tab: id, by: label });
  }

  async function detach(id: string, x: number, y: number) {
    if (tabs.length === 1 && !tabs[0].path) return; // ein leerer Tab bleibt
    await openInNewWindow(id, x, y);
    await dropTab(id, false);
  }

  const shell: ShellApi = {
    tabs: tabBar,
    info: (i) => {
      const t = tabs.find((x) => x.id === active);
      if (t && (t.title !== i.title || t.dirty !== i.dirty || t.path !== i.path)) Object.assign(t, i);
    },
    inNewTab,
    showTab,
    closeTab: () => closeTab(),
    newTab,
    cycle,
  };

  /** Fenster nicht mit ungespeicherten Änderungen schließen, ohne zu fragen. */
  async function guardClose() {
    if (!isTauri) return;
    const { getCurrentWindow } = await import('@tauri-apps/api/window');
    unlisten.push(
      await getCurrentWindow().onCloseRequested(async (event) => {
        const mine = new Set(tabs.map((t) => t.id));
        const dirty = (await summaries()).filter((s) => mine.has(s.tab) && s.dirty);
        if (dirty.length) {
          const ok = await confirmDialog({
            title: 'Ungespeicherte Änderungen',
            message:
              dirty.length === 1
                ? `„${dirty[0].title}“ wurde geändert und noch nicht gespeichert.`
                : `${dirty.length} Dokumente in diesem Fenster wurden geändert und noch nicht gespeichert.`,
            okLabel: 'Verwerfen und schließen',
            cancelLabel: 'Zurück',
            danger: true,
          });
          if (!ok) {
            event.preventDefault();
            return;
          }
        }
        for (const t of tabs) await callTab(t.id, 'tab_close').catch(() => undefined);
      }),
    );
  }

  onMount(async () => {
    label = await windowLabel();
    const known = await summaries();
    const byId = new Map(known.map((s) => [s.tab, s]));
    let stored: { tabs?: string[]; active?: string } = {};
    try {
      stored = JSON.parse(sessionStorage.getItem(STORE) ?? '{}');
    } catch {
      stored = {};
    }
    const ids = (stored.tabs ?? []).filter((id) => byId.has(id));
    // Ein herausgezogener Tab kommt über die Adresse.
    const params = new URLSearchParams(location.search);
    const incoming = params.get('tab');
    if (incoming && byId.has(incoming) && !ids.includes(incoming)) ids.push(incoming);
    if (incoming) history.replaceState(null, '', location.pathname);
    if (!ids.length) ids.push(await createTab());
    tabs = ids.map((id) => info(byId.get(id), id));
    const first = incoming && ids.includes(incoming) ? incoming : ids.includes(stored.active ?? '') ? stored.active! : ids[0];
    setActiveTab(first);
    active = first;
    remember();
    unlisten.push(
      await listenTabs((msg) => {
        if (msg.kind === 'taken' && msg.by !== label && tabs.some((t) => t.id === msg.tab)) dropTab(msg.tab, false);
      }),
    );
    guardClose();
    if (label === 'main' || !isTauri) startAutoUpdate(() => tabs.every((t) => !t.path));
  });
  onDestroy(() => unlisten.forEach((f) => f()));
</script>

{#snippet tabBar()}
  <TabBar
    {tabs}
    {active}
    onSelect={activate}
    onClose={(id) => closeTab(id)}
    onNew={newTab}
    onMove={move}
    onAdopt={adopt}
    onDetach={detach}
  />
{/snippet}

{#if active}
  {#key active}
    <App {shell} />
  {/key}
{/if}
