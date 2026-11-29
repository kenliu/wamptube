// "Check for updates…" in Webamp's main (Winamp logo) menu, above "Exit".
// update.rs compares this build's commit with the rolling `latest` GitHub
// release; when that is newer, its download page opens in the browser.
// Installing stays manual.
import { invoke } from '@tauri-apps/api/core';

type UpdateInfo = { current: string | null; latest: string; newer: boolean };
type Notify = (text: string, err?: boolean) => void;

const short = (sha: string) => sha.slice(0, 7);

async function checkForUpdates(notify: Notify) {
  notify('Checking for updates…');
  try {
    const u = await invoke<UpdateInfo>('check_update');
    if (!u.current) {
      notify(`Local build; the latest release is ${short(u.latest)}.`);
    } else if (u.newer) {
      notify(`Newer build ${short(u.latest)} (you have ${short(u.current)}): opening the download page.`);
      await invoke('open_release_page');
    } else {
      notify(`Up to date (${short(u.current)}).`);
    }
  } catch (e) {
    notify(String(e), true);
  }
}

export function installUpdateMenuItem(notify: Notify) {
  const addTo = (menu: Element) => {
    if (menu.querySelector(':scope > .wamptube-update')) return;
    const exit = [...menu.children].find((li) => li.textContent === 'Exit');
    if (!exit) return;
    const li = document.createElement('li');
    li.className = 'wamptube-update';
    li.textContent = 'Check for updates…';
    li.addEventListener('click', () => void checkForUpdates(notify)); // Webamp closes the menu
    menu.insertBefore(li, exit);
  };
  new MutationObserver(() => {
    document.getElementById('webamp-context-menu')?.querySelectorAll('ul.context-menu').forEach(addTo);
  }).observe(document.body, { childList: true, subtree: true });
}
