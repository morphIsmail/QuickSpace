import { t } from "./i18n.js";
import Sortable from "sortablejs";
import { invoke } from "@tauri-apps/api/core";
import { availability } from "./availability.js";
import { createElement, Folder, FolderOpen, FileText, Download, Image, Camera, Video, Music, Code, Briefcase, Archive, Book, GraduationCap, Star, Heart, HardDrive, Globe, Terminal, Settings, Package } from "lucide";

const icons = { folder: Folder, "folder-open": FolderOpen, "file-text": FileText, download: Download,
  image: Image, camera: Camera, video: Video, music: Music, code: Code, briefcase: Briefcase, archive: Archive,
  book: Book, "graduation-cap": GraduationCap, star: Star, heart: Heart, "hard-drive": HardDrive,
  globe: Globe, terminal: Terminal, settings: Settings, package: Package };

export function cardIcon(name, stroke = "currentColor") {
  return createElement(icons[name] ?? Folder, {stroke, "aria-hidden": "true"});
}

export function drawCard(element, folder) {
  const icon = cardIcon(folder.icon, folder.color);
  const label = document.createElement("span");
  label.textContent = folder.name;
  element.replaceChildren(icon, label);
}

export function library(openCard, showMenu, reorder, report) {
  const query = document.querySelector("#query");
  const clear = document.querySelector("#clear");
  const nav = document.querySelector("#categories");
  const grid = document.querySelector("#grid");
  const empty = document.querySelector("#empty");
  const title = document.querySelector("#empty-title");
  const browse = document.querySelector("#browse-empty");
  const count = document.querySelector("#count");
  const checks = availability(grid);
  const cardsById = new Map();
  const searchText = new Map();
  let folders = [], categories = [], names = new Map(), selected = null;
  let ready = false;
  let remember = true;
  let saveSelection = Promise.resolve();
  let mode = "grid";
  let sorting = false;
  let dragged = false;
  const sortable = Sortable.create(grid, {
    forceFallback: true, fallbackTolerance: 6, animation: 120, draggable: ".card",
    onStart() { dragged = true; },
    async onEnd(event) {
      setTimeout(() => { dragged = false; }, 0);
      if (event.newIndex === event.oldIndex) return;
      sorting = true;
      sortable.option("disabled", true);
      try {
        await reorder(selected, Array.from(grid.children, card => card.dataset.id));
      } catch (error) { report(error); }
      finally { sorting = false; render(); }
    }
  });

  function render() {
    const term = query.value.trim().toLowerCase();
    const systemTab = selected === "favorite" || selected === "recent";
    sortable.option("disabled", sorting || !!term || systemTab);
    let visible;
    if (term) {
      visible = folders.filter(f => searchText.get(f.id).includes(term));
    } else if (selected === "favorite") {
      visible = folders.filter(f => f.favorite);
    } else if (selected === "recent") {
      visible = folders.filter(f => f.lastOpenedAt).sort((a,b) =>
        Date.parse(b.lastOpenedAt) - Date.parse(a.lastOpenedAt) ||
        b.lastOpenedAt.replace("Z","").localeCompare(a.lastOpenedAt.replace("Z",""))).slice(0,10);
    } else {
      visible = selected ? folders.filter(f => f.categoryId === selected) : folders;
    }
    grid.dataset.mode = mode;
    const focusedId = grid.contains(document.activeElement) ? document.activeElement.dataset.id : null;
    const cards = visible.map(folder => {
      if (cardsById.has(folder.id)) return cardsById.get(folder.id);
      const card = document.createElement("button");
      card.className = "card";
      card.title = folder.path;
      card.dataset.id = folder.id;
      card.dataset.path = folder.path;
      drawCard(card, folder);
      if (mode === "list") {
        const path = document.createElement("small");
        path.className = "folder-path";
        path.textContent = folder.path;
        card.append(path);
      }
      const badge = document.createElement("small");
      badge.className = "offline-badge";
      badge.textContent = t("Unavailable");
      card.append(badge);
      card.addEventListener("click", () => { if (!dragged && !sorting) openCard(folder.id); });
      card.addEventListener("contextmenu", event => {
        event.preventDefault();
        if (!sorting) showMenu(folder, event, card);
      });
      cardsById.set(folder.id, card);
      return card;
    });
    if (grid.childElementCount !== cards.length || cards.some((card,i) => card !== grid.children[i])) {
      grid.replaceChildren(...cards);
    }
    checks.observe(cards);
    if (focusedId) (cards.find(c => c.dataset.id === focusedId) ?? cards[0] ?? query).focus({preventScroll:true});
    grid.hidden = !cards.length;
    empty.hidden = !!cards.length;
    title.textContent = term ? t("No matching cards") : selected === "favorite" ? t("No favourites yet")
      : selected === "recent" ? t("No recent cards yet") : selected ? t("This category has no cards yet") : t("Your favourite folders are always within reach");
    browse.hidden = !ready || !!selected || !!term || folders.length > 0;
    document.querySelector("#empty-hint").hidden = browse.hidden;
    clear.hidden = !query.value;
    count.textContent = t("Cards · {0}", visible.length);
    for (const button of nav.children) {
      button.setAttribute("aria-pressed", String(!term && (button.dataset.id || null) === selected));
    }
  }

  function resetSearch() {
    query.value = "";
    render();
    query.focus({preventScroll: true});
  }
  query.addEventListener("input", render);
  clear.addEventListener("click", resetSearch);

  function setConfig(config, restore = false) {
    remember = config.settings.rememberCategory;
    if (!ready || restore) selected = remember ? config.settings.lastCategoryId : null;
    ready = true;
    categories = [...config.categories].sort((a,b) => a.order - b.order);
    folders = [...config.folders].sort((a,b) => a.order - b.order);
    checks.setFolders(folders);
    mode = config.settings.viewMode;
    names = new Map(categories.map(c => [c.id, c.name]));
    cardsById.clear();
    searchText.clear();
    for (const f of folders) {
      searchText.set(f.id, [f.name, f.path, names.get(f.categoryId) ?? ""].join("\u0000").toLowerCase());
    }
    const tabs = [{ id: "", name: t("All") }];
    if (config.settings.showFavorites) tabs.push({id:"favorite", name:t("Favourites")});
    if (config.settings.showRecent) tabs.push({id:"recent", name:t("Recent")});
    tabs.push(...categories);
    if (!tabs.some(c => c.id === selected)) selected = null;
    nav.replaceChildren(...tabs.map(c => {
      const button = document.createElement("button");
      button.dataset.id = c.id;
      if (c.color) {
        const dot = document.createElement("span");
        dot.className = "dot";
        dot.style.backgroundColor = c.color;
        button.append(dot);
      }
      button.append(document.createTextNode(c.name));
      button.addEventListener("click", () => {
        selected = c.id || null;
        const value = selected;
        if (remember) saveSelection = saveSelection.then(() => invoke("update_setting",{setting:{type:"category",value}})).catch(report);
        resetSearch();
        button.scrollIntoView({block:"nearest", inline:"nearest"});
      });
      return button;
    }));
    render();
  }
  function navigate(key) {
    const items = Array.from(grid.children);
    if (!items.length) return;
    const index = items.indexOf(document.activeElement);
    const columns = getComputedStyle(grid).gridTemplateColumns.split(" ").length;
    const delta = {ArrowLeft:-1, ArrowRight:1, ArrowUp:-columns, ArrowDown:columns}[key];
    items[index < 0 ? 0 : Math.max(0, Math.min(items.length - 1, index + delta))].focus();
  }
  function markOpen(id, available) {
    const folder = folders.find(f => f.id === id);
    if (folder) checks.remember(folder.path, available);
  }
  return { setConfig, resetSearch, navigate, markOpen, onShow() { if (!remember) selected = null; resetSearch(); }, get categoryId() { return names.has(selected) ? selected : null; } };
}
