// Schnittstelle der Dokumentansicht zu den Tabs ihres Fensters.
import type { Snippet } from 'svelte';
import type { Doc } from './api';

/** Ergebnis eines Öffnens: Dokument, schon offener Tab oder nichts. */
export type OpenResult = Doc | { already_open: string } | null | undefined;

export type TabInfo = { id: string; title: string | null; dirty: boolean; path: string | null };

export type TabSummary = { tab: string; path: string | null; title: string | null; dirty: boolean };

export type ShellApi = {
  /** Die Tab-Leiste zum Einfügen unter der Menüleiste. */
  tabs: Snippet;
  /** Angaben des aktiven Tabs (Titel, ungespeichert, Pfad). */
  info: (i: { title: string | null; dirty: boolean; path: string | null }) => void;
  /** Neuen Tab anlegen, `job` darin ausführen und ihn bei Erfolg zeigen. */
  inNewTab: (job: (tab: string) => Promise<OpenResult>) => Promise<boolean>;
  /** Tab dieses Fensters zeigen; false, wenn er in einem anderen Fenster liegt. */
  showTab: (id: string) => boolean;
  closeTab: () => Promise<void>;
  newTab: () => Promise<void>;
  cycle: (step: 1 | -1) => void;
};

export function isAlreadyOpen(r: OpenResult): r is { already_open: string } {
  return !!r && typeof r === 'object' && 'already_open' in r;
}
