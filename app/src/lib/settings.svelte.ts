// Einstellungen der Oberfläche, die für alle Dokumente und Fenster gelten.

function load(key: string, fallback: boolean): boolean {
  try {
    const v = localStorage.getItem(key);
    return v === null ? fallback : v === '1';
  } catch {
    return fallback;
  }
}

export const settings = $state({
  /** Nerd-Modus: der ganze Quelltext ist bearbeitbar, ohne Rückfrage. */
  nerd: load('formavium.nerd', false),
});

export function setNerd(on: boolean) {
  settings.nerd = on;
  try {
    localStorage.setItem('formavium.nerd', on ? '1' : '0');
  } catch {
    /* ohne Speicher nur für diese Sitzung */
  }
}

// Andere Fenster übernehmen den Schalter sofort.
if (typeof window !== 'undefined') {
  window.addEventListener('storage', (e) => {
    if (e.key === 'formavium.nerd') settings.nerd = e.newValue === '1';
  });
}
