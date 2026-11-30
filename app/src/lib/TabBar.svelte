<script lang="ts">
  // Tabs eines Fensters. Ziehen ordnet um; in die Leiste eines anderen
  // Fensters ziehen gibt den Tab dorthin ab; außerhalb jedes Fensters
  // loslassen öffnet ihn in einem neuen Fenster.
  import type { TabInfo } from './shell';
  import { outsideWindow, TAB_PREFIX, TAB_TYPE } from './windows';

  type Props = {
    tabs: TabInfo[];
    active: string;
    onSelect: (id: string) => void;
    onClose: (id: string) => void;
    onNew: () => void;
    onMove: (id: string, to: number) => void;
    onAdopt: (id: string, at: number) => void;
    onDetach: (id: string, x: number, y: number) => void;
  };
  let { tabs, active, onSelect, onClose, onNew, onMove, onAdopt, onDetach }: Props = $props();

  let dropAt = $state<number | null>(null);
  let dragging = $state<string | null>(null);
  let bar = $state<HTMLDivElement>();

  const name = (t: TabInfo) => t.title || (t.path ? t.path.split(/[\\/]/).pop() : null) || 'Neuer Tab';

  function start(e: DragEvent, id: string) {
    dragging = id;
    e.dataTransfer!.setData(TAB_TYPE, TAB_PREFIX + id);
    e.dataTransfer!.effectAllowed = 'move';
  }

  /** Einfügestelle aus der Zeigerposition: vor dem ersten Tab, dessen Mitte rechts liegt. */
  function indexAt(x: number): number {
    const els = Array.from(bar?.querySelectorAll<HTMLElement>('.tab') ?? []);
    const i = els.findIndex((el) => {
      const r = el.getBoundingClientRect();
      return x < r.left + r.width / 2;
    });
    return i < 0 ? els.length : i;
  }

  function over(e: DragEvent) {
    if (!e.dataTransfer?.types.includes(TAB_TYPE)) return;
    e.preventDefault();
    e.dataTransfer.dropEffect = 'move';
    dropAt = indexAt(e.clientX);
  }

  function drop(e: DragEvent) {
    const data = e.dataTransfer?.getData(TAB_TYPE) ?? '';
    const at = dropAt ?? tabs.length;
    dropAt = null;
    if (!data.startsWith(TAB_PREFIX)) return;
    e.preventDefault();
    const id = data.slice(TAB_PREFIX.length);
    if (tabs.some((t) => t.id === id)) onMove(id, at);
    else onAdopt(id, at);
  }

  function end(e: DragEvent, id: string) {
    dragging = null;
    dropAt = null;
    // Nirgends angenommen und außerhalb des Fensters: eigenes Fenster.
    if (e.dataTransfer?.dropEffect === 'none' && outsideWindow(e)) onDetach(id, e.screenX, e.screenY);
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="tabs"
  role="tablist"
  tabindex="-1"
  aria-label="Geöffnete Dokumente"
  bind:this={bar}
  ondragover={over}
  ondragleave={(e) => {
    if (!(e.relatedTarget instanceof Node && bar?.contains(e.relatedTarget))) dropAt = null;
  }}
  ondrop={drop}
>
  {#each tabs as t, i (t.id)}
    <div
      class="tab"
      class:active={t.id === active}
      class:dragging={dragging === t.id}
      class:drop-before={dropAt === i}
      class:drop-after={dropAt === tabs.length && i === tabs.length - 1}
      role="tab"
      tabindex={t.id === active ? 0 : -1}
      aria-selected={t.id === active}
      title={t.path ?? 'Noch kein Dokument'}
      draggable="true"
      ondragstart={(e) => start(e, t.id)}
      ondragend={(e) => end(e, t.id)}
      onclick={() => onSelect(t.id)}
      onauxclick={(e) => {
        if (e.button === 1) onClose(t.id);
      }}
      onkeydown={(e) => {
        if (e.key === 'Enter' || e.key === ' ') onSelect(t.id);
      }}
    >
      <span class="label">{name(t)}</span>
      {#if t.dirty}<span class="dot" title="Ungespeichert">●</span>{/if}
      <button
        class="x"
        tabindex="-1"
        title="Tab schließen (Strg+W)"
        aria-label="Tab {name(t)} schließen"
        onclick={(e) => {
          e.stopPropagation();
          onClose(t.id);
        }}>×</button
      >
    </div>
  {/each}
  <button class="new" title="Neuer Tab (Strg+T)" aria-label="Neuer Tab" onclick={onNew}>＋</button>
</div>

<style>
  .tabs {
    display: flex;
    align-items: flex-end;
    gap: 2px;
    min-height: 32px;
    padding: 4px 8px 0;
    background: var(--panel-2);
    border-bottom: 1px solid var(--line);
    overflow-x: auto;
    scrollbar-width: none;
  }
  .tab {
    position: relative;
    display: flex;
    align-items: center;
    gap: 6px;
    max-width: 220px;
    min-width: 0;
    height: 28px;
    padding: 0 6px 0 12px;
    font: 12px var(--ui);
    color: var(--muted);
    background: transparent;
    border: 1px solid transparent;
    border-bottom: none;
    border-radius: 7px 7px 0 0;
    cursor: default;
    user-select: none;
  }
  .tab:hover {
    color: var(--text);
    background: var(--field-hover);
  }
  .tab.active {
    color: var(--text);
    background: var(--panel);
    border-color: var(--line);
    margin-bottom: -1px;
    height: 29px;
  }
  .tab.dragging {
    opacity: 0.45;
  }
  .tab.drop-before::before,
  .tab.drop-after::after {
    content: '';
    position: absolute;
    top: 4px;
    bottom: 4px;
    width: 2px;
    background: var(--accent);
    border-radius: 1px;
  }
  .tab.drop-before::before {
    left: -2px;
  }
  .tab.drop-after::after {
    right: -2px;
  }
  .label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .dot {
    font-size: 8px;
    color: var(--accent-strong);
  }
  .x {
    width: 18px;
    height: 18px;
    display: grid;
    place-items: center;
    padding: 0;
    border: none;
    border-radius: 4px;
    background: none;
    color: inherit;
    font: 14px/1 var(--ui);
    opacity: 0;
    cursor: pointer;
  }
  .tab:hover .x,
  .tab.active .x {
    opacity: 0.7;
  }
  .x:hover {
    opacity: 1;
    background: var(--line);
  }
  .new {
    align-self: center;
    width: 24px;
    height: 24px;
    margin-left: 2px;
    padding: 0;
    border: none;
    border-radius: 5px;
    background: none;
    color: var(--muted);
    font: 15px/1 var(--ui);
    cursor: pointer;
  }
  .new:hover {
    color: var(--text);
    background: var(--field-hover);
  }
</style>
