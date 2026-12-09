import { t } from "./i18n.js";
import { invoke } from "@tauri-apps/api/core";
import { choices, colorChoices } from "./choices.js";
import { cardIcon, drawCard } from "./library.js";

const iconNames = {
  folder: "Folder", "folder-open": "Open folder icon", "file-text": "Document",
  download: "Downloads", image: "Image", camera: "Camera", video: "Video", music: "Music",
  code: "Code", briefcase: "Work", archive: "Archive", book: "Book", "graduation-cap": "Education",
  star: "Star", heart: "Heart", "hard-drive": "Drive", globe: "Network", terminal: "Terminal",
  settings: "Settings", package: "Box",
};

export function cardEditor({ refresh, report, openFolder, currentCategory }) {
  const byId = id => document.getElementById(id);
  const dialog = byId("card-editor");
  const form = byId("card-form");
  const menu = byId("card-menu");
  const action = byId("card-action");
  const name = byId("card-name");
  const path = byId("card-path");
  const category = byId("card-category");
  const icon = choices(byId("card-icon"), Object.entries(iconNames), (label, value) => label.append(cardIcon(value)));
  const color = colorChoices(byId("card-color"));
  const save = byId("save-card");
  const status = byId("card-status");
  let shortcut = false;
  let config, target, editing, pending = false, autoName = "", confirmations = {}, warning = null;

  function categoryOptions(select, selected) {
    const categories = [...config.categories].sort((a,b) => a.order - b.order);
    select.replaceChildren(new Option(t("No category"), ""), ...categories.map(c => new Option(c.name, c.id)));
    select.value = selected ?? "";
  }

  function preview() {
    drawCard(byId("card-preview"), {name: name.value.trim() || t("Card name"), icon: icon.value, color: color.value});
  }

  function updateName(force) {
    const typed = path.value.trim().replace(/[\\/]+$/, "");
    let basename = typed.split(/[\\/]/).pop() || path.value.trim();
    if (shortcut && /^https?:\/\//i.test(typed)) {
      try { basename = new URL(typed).hostname; } catch { /* Continue editing a partial URL. */ }
    }
    if (force || !name.value || name.value === autoName) {
      name.value = basename;
      autoName = basename;
    }
  }

  function resetWarnings() {
    warning = null;
    confirmations = {};
    status.hidden = true;
    save.textContent = t("Save");
  }
  path.addEventListener("input", () => { updateName(false); resetWarnings(); });
  form.addEventListener("input", preview);
  byId("pick-path").onclick = async () => {
    try {
      const picked = await invoke("pick_card_path", {executable:shortcut});
      if (picked) { path.value = picked; updateName(true); resetWarnings(); preview(); }
    } catch (error) {
      status.textContent = t(error?.message) || t("Could not select the path.");
      status.hidden = false;
    }
  };

  function show(dialogElement) {
    dialogElement.showModal();
    invoke("set_editor_open", {open:true}).catch(report);
  }
  for (const element of [dialog, action]) {
    element.addEventListener("close", () => invoke("set_editor_open", {open:!!document.querySelector("dialog[open]")}).catch(report));
    element.addEventListener("cancel", event => { if (pending) event.preventDefault(); });
  }

  function open(folder = null, dropped = "", addShortcut = false) {
    if (!config || document.querySelector("dialog[open]")) return;
    shortcut = folder ? ["program","website"].includes(folder.kind) : addShortcut;
    dialog.querySelector('label[for="card-path"]').textContent = shortcut ? t("Program path or website address") : t("Folder path");
    path.placeholder = shortcut ? t("C:\\…\\editor.exe or https://example.com") : "";
    byId("pick-path").textContent = shortcut ? t("Choose EXE…") : t("Choose folder…");
    editing = folder?.id ?? null;
    byId("card-heading").textContent = editing ? t("Edit shortcut") : shortcut ? t("Add shortcut") : t("Add folder");
    path.value = folder?.path ?? dropped;
    name.value = folder?.name ?? "";
    autoName = "";
    if (!folder) updateName(true);
    categoryOptions(category, folder ? folder.categoryId : currentCategory());
    icon.value = folder?.icon ?? (shortcut ? "globe" : "folder");
    color.value = folder?.color ?? "#DCB264";
    resetWarnings();
    preview();
    show(dialog);
    (dropped ? name : path).focus();
  }
  byId("cancel-card").onclick = () => dialog.close();
  form.addEventListener("submit", async event => {
    event.preventDefault();
    if (pending) return;
    if (warning) confirmations[warning] = true;
    const kind = !shortcut ? "folder" : /^[a-z][a-z0-9+.-]*:\/\//i.test(path.value.trim()) ? "website" : "program";
    const fields = {kind, name:name.value, path:path.value, categoryId:category.value || null, icon:icon.value, color:color.value};
    pending = true;
    form.inert = true;
    try {
      await invoke("save_card", {id:editing, fields, confirmed:confirmations});
      dialog.close();
      await refresh().catch(report);
    } catch (error) {
      warning = ["unavailable", "duplicate"].includes(error?.code) ? error.code : null;
      status.textContent = t(error?.message) || t("Could not save the shortcut.");
      save.textContent = warning ? t("Save anyway") : t("Save");
      status.hidden = false;
    } finally {
      pending = false;
      form.inert = false;
    }
  });

  function showMenu(folder, event, card) {
    target = folder;
    menu.querySelector('[data-action="open"]').textContent = ({program:t("Run program"), website:t("Open website")})[folder.kind] ?? t("Open folder");
    menu.querySelector('[data-action="favorite"]').textContent = folder.favorite ? t("Remove from favourites") : t("Add to favourites");
    menu.showPopover();
    const rect = card.getBoundingClientRect();
    const x = event.clientX || rect.left;
    const y = event.clientY || rect.bottom;
    menu.style.left = Math.max(0, Math.min(x, innerWidth - menu.offsetWidth)) + "px";
    menu.style.top = Math.max(0, Math.min(y, innerHeight - menu.offsetHeight)) + "px";
    menu.querySelector("button").focus();
  }

  async function change(change) {
    await invoke("change_cards", {change});
    await refresh().catch(report);
  }
  async function applyAction() {
    if (pending) return;
    const moving = action.dataset.action === "move";
    pending = true;
    byId("apply-action").disabled = byId("cancel-action").disabled = true;
    try {
      await change(moving ? {type:"move", id:target.id, categoryId:byId("move-category").value || null} : {type:"delete", id:target.id});
      action.close();
    } catch (error) {
      byId("action-status").textContent = t(error?.message) || t("Could not change the shortcut.");
      byId("action-status").hidden = false;
    } finally {
      pending = false;
      byId("apply-action").disabled = byId("cancel-action").disabled = false;
    }
  }
  byId("cancel-action").onclick = () => action.close();
  byId("apply-action").onclick = applyAction;
  menu.addEventListener("click", async event => {
    const choice = event.target.closest("button")?.dataset.action;
    if (!choice) return;
    menu.hidePopover();
    if (choice === "edit") return open(target);
    if (choice === "open") return openFolder(target.id);
    if (choice === "favorite") {
      try { await change({type:"favorite", id:target.id, value:!target.favorite}); }
      catch (error) { report(error); }
      return;
    }
    if (choice === "copy") {
      try { await navigator.clipboard.writeText(target.path); report({message:t("Path copied.")}); }
      catch { report({message:t("Could not copy the path.")}); }
      return;
    }
    if (choice === "delete" && !config.settings.confirmDelete) {
      try { await change({type:"delete", id:target.id}); } catch (error) { report(error); }
      return;
    }
    const moving = choice === "move";
    action.dataset.action = choice;
    byId("action-heading").textContent = moving ? t("Move to category") : t("Delete shortcut?");
    byId("action-name").textContent = moving ? target.name : "«" + target.name + "».";
    categoryOptions(byId("move-category"), target.categoryId);
    byId("move-category").hidden = !moving;
    byId("apply-action").textContent = moving ? t("Move") : t("Delete shortcut");
    byId("action-status").hidden = true;
    show(action);
    (moving ? byId("move-category") : byId("cancel-action")).focus();
  });
  return { open, showMenu, change, setConfig(value) { config = value; } };
}
