import { bindMarkup, setLanguage, t } from "./js/i18n.js";
import { getVersion } from "@tauri-apps/api/app";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { ChevronDown, createIcons, FolderOpen, FolderPlus, Link, Search, Settings, Tags, X } from "lucide";
import { library } from "./js/library.js";
import { categoryEditor } from "./js/categories.js";
import { cardEditor } from "./js/cards.js";
import { librarySettings } from "./js/library-settings.js";

bindMarkup(document.body);
createIcons({ icons: { ChevronDown, FolderOpen, FolderPlus, Link, Search, Settings, Tags, X } });

document.addEventListener("contextmenu", event => {
  const field = event.target;
  const textInput = field instanceof HTMLInputElement &&
    ["text", "search", "url", "email", "tel", "password", "number"].includes(field.type);
  if (!textInput && !(field instanceof HTMLTextAreaElement) && !field.isContentEditable) {
    event.preventDefault();
  }
});

if (isTauri()) {
  const versionLabel = document.getElementById("app-version");
  const hideButton = document.getElementById("hide");
  const errorLabel = document.getElementById("error");
  const shortcutLabel = document.getElementById("shortcut");
  const shortcutHint = document.getElementById("shortcut-hint");
  const shortcutChoice = document.getElementById("shortcut-choice");
  const search = document.querySelector("#query");
  const manage = document.querySelector("#manage");
  const addButton = document.querySelector("#add-card");
  const shortcutButton = document.querySelector("#add-shortcut");
  async function openFolder(id) {
    errorLabel.hidden = true;
    try {
      await invoke("open_saved_folder",{id});
      view.markOpen(id, true);
      await refresh();
    } catch (error) {
      if (["unavailable","access_denied","not_directory"].includes(error?.code)) view.markOpen(id, false);
      showError(error);
    }
  }
  const cards = cardEditor({refresh, report:showError, openFolder, currentCategory:() => view.categoryId});
  const view = library(openFolder, cards.showMenu, (categoryId, ids) => cards.change({type:"reorder", categoryId, ids}), showError);
  const editor = categoryEditor(refresh, showError);
  const settings = librarySettings(refresh, showError);
  let latestRefresh = 0;
  let version;
  async function refresh(restoreTab = false) {
    const request = ++latestRefresh;
    const snapshot = await invoke("get_config");
    if (request !== latestRefresh) return;
    setLanguage(snapshot.config.settings.language);
    displayVersion();
    view.setConfig(snapshot.config,restoreTab);
    cards.setConfig(snapshot.config);
    settings.setConfig(snapshot.config);
    addButton.hidden = shortcutButton.hidden = false;
    editor.setCategories(snapshot.config.categories);
    manage.hidden = false;
    await displayShortcut();
    if (snapshot.restored) showError({message:t("Configuration restored from backup.")});
  }
  manage.onclick = () => editor.open().catch(showError);
  shortcutButton.onclick = () => cards.open(null, "", true);
  addButton.onclick = () => cards.open();
  document.querySelector("#browse-empty").onclick = () => cards.open();
  await listen("launcher-shown", () => { if (!document.querySelector("dialog[open]")) view.onShow(); });
  await listen("settings-changed", () => refresh().catch(showError));
  await listen("launcher-error", ({payload}) => showError(payload));
  await listen("tray-action", ({payload}) => {
    if (document.querySelector("dialog[open]")) return;
    if (payload === "settings") settings.open();
    else if (payload === "add") cards.open();
  });
  await getCurrentWebview().onDragDropEvent(({payload}) => {
    const launcher = document.querySelector(".launcher");
    if (payload.type === "enter" && !document.querySelector("dialog[open]")) launcher.classList.add("drop-target");
    if (payload.type === "drop" || payload.type === "leave") launcher.classList.remove("drop-target");
    if (payload.type !== "drop" || document.querySelector("dialog[open]")) return;
    if (payload.paths.length === 1) cards.open(null, payload.paths[0]);
    else showError({message:t("Drag one folder at a time to add it.")});
  });

  function showError(error) {
    errorLabel.textContent = t(error?.message) || t("Could not complete the action.");
    errorLabel.hidden = false;
  }

  function hideLauncher() {
    invoke("hide_launcher").catch(showError);
  }

  hideButton.hidden = false;
  hideButton.addEventListener("click", hideLauncher);
  document.addEventListener("keydown", (event) => {
    if (event.defaultPrevented || event.isComposing || document.querySelector("dialog[open], :popover-open")) return;
    if (event.altKey || event.metaKey || event.shiftKey) return;
    if (event.ctrlKey) {
      const tab = /^Digit([1-9])$/.exec(event.code);
      if (event.code === "KeyF") { search.focus(); search.select(); }
      else if (event.code === "KeyN" && !event.repeat) addButton.click();
      else if (event.code === "Comma" && !event.repeat) document.querySelector("#settings").click();
      else if (tab) document.querySelector("#categories").children[Number(tab[1]) - 1]?.click();
      else return;
    } else if (event.key === "Escape" && !event.repeat) hideLauncher();
    else if (event.key.startsWith("Arrow") && (event.target.closest("#grid .card") ||
      (event.target === search && ["ArrowDown","ArrowUp"].includes(event.key)))) {
      view.navigate(event.key);
    } else if (event.key === "Enter" && (event.target === search || event.target.closest("#grid .card"))) {
      if (!event.repeat) (event.target.closest("#grid .card") ?? document.querySelector("#grid .card"))?.click();
    } else {
      return;
    }
    event.preventDefault();
  });

  version = await getVersion().catch(() => null);
  function displayVersion() {
    versionLabel.textContent = version ? t("Version {0}", version) : t("Could not read the version");
    document.querySelector("#about-version").textContent = versionLabel.textContent;
  }

  async function displayShortcut() {
    const binding = await invoke("current_shortcut");
    shortcutChoice.hidden = !!binding;
    shortcutHint.textContent = binding ? t("Show or hide window · {0}", binding.split("+").join(" + ")) : t("Global keyboard shortcut unavailable.");
    shortcutLabel.hidden = false;
  }

  try {
    await refresh();
    const [first,restored] = await invoke("startup_notice");
    document.querySelector("#first-start").hidden = !first;
    if (restored) showError({message:t("Configuration restored from backup.")});
    view.resetSearch();
  } catch (error) {
    showError(error);
  }

  const launcher = document.querySelector(".launcher");
  const results = document.querySelector("#results");
  const categories = document.querySelector("#categories");
  let lastHeight = 0;
  function fitWindow() {
    const chrome = Array.from(launcher.children).filter(el => el !== results)
      .reduce((sum, el) => sum + el.getBoundingClientRect().height, 2);
    const content = results.querySelector("#grid").hidden ? document.querySelector("#empty") : document.querySelector("#grid");
    const editorHeight = document.querySelector("#card-editor[open], #library-settings[open]") ? 520 : 0;
    const height = Math.max(editorHeight, Math.ceil(chrome + categories.offsetHeight + content.getBoundingClientRect().height + 32));
    if (height !== lastHeight) {
      lastHeight = height;
      invoke("set_launcher_height", {height}).catch(showError);
    }
  }
  const resize = new ResizeObserver(fitWindow);
  const dialogs = new MutationObserver(fitWindow);
  for (const el of document.querySelectorAll("#card-editor, #library-settings")) dialogs.observe(el, {attributes:true, attributeFilter:["open"]});
  for (const el of [...launcher.children, categories, document.querySelector("#empty"), document.querySelector("#grid")]) resize.observe(el);
}
