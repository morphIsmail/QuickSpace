import { t } from "./i18n.js";
import { invoke } from "@tauri-apps/api/core";

// Probe only cards in the scroll viewport. Reuse results across renders and tabs.
export function availability(grid) {
  const cache = new Map();
  const running = new Set();
  const waiting = new Map();
  const shown = new Map();
  let activePaths = new Set();

  function paint(card, available) {
    card.classList.toggle("unavailable", !available);
    card.title = available ? card.dataset.path : t("{0} — target unavailable", card.dataset.path);
  }

  function remember(path, available) {
    if (!activePaths.has(path)) return;
    cache.set(path, {available, checked: Date.now()});
    for (const card of shown.values()) {
      if (card.dataset.path === path) paint(card, available);
    }
  }

  function drain() {
    while (running.size < 3 && waiting.size) {
      const [path, card] = waiting.entries().next().value;
      waiting.delete(path);
      if (running.has(path) || !card.isConnected) continue;
      running.add(path);
      invoke("check_saved_folder", {id:card.dataset.id}).then(([actual, available]) => {
        if (actual === path) remember(path, available);
      }).catch(() => {
        // A removed card or an interrupted probe leaves its status unknown.
      }).finally(() => { running.delete(path); drain(); });
    }
  }

  const observer = new IntersectionObserver(entries => {
    for (const {target, isIntersecting} of entries) {
      if (!target.isConnected) continue;
      const path = target.dataset.path;
      if (!isIntersecting) {
        shown.delete(target.dataset.id);
        if (waiting.get(path) === target) waiting.delete(path);
        continue;
      }
      shown.set(target.dataset.id, target);
      const result = cache.get(path);
      if (result) paint(target, result.available);
      if (!result || Date.now() - result.checked > 30000) waiting.set(path, target);
    }
    drain();
  }, {root:grid.parentElement});

  return {
    setFolders(folders) {
      activePaths = new Set(folders.map(f => f.path));
      for (const path of cache.keys()) if (!activePaths.has(path)) cache.delete(path);
    },
    observe(cards) {
      observer.disconnect();
      waiting.clear();
      shown.clear();
      for (const card of cards) {
        const result = cache.get(card.dataset.path);
        if (result) paint(card, result.available);
        observer.observe(card);
      }
    },
    remember,
  };
}
