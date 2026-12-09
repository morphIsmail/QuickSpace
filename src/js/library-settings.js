import { languages, t } from "./i18n.js";
import { invoke } from "@tauri-apps/api/core";

export function librarySettings(refresh, report) {
  const byId = id => document.getElementById(id);
  const dialog = byId("library-settings");
  const mode = byId("view-mode");
  const history = byId("record-history");
  const clear = byId("clear-history");
  const status = byId("library-status");
  const fields = [...dialog.querySelectorAll("[data-pref]")];
  const panels = [...dialog.querySelectorAll("[data-panel]")];
  const groups = [...byId("settings-groups").children];
  const key = byId("global-key");
  const actions = {windowWidth:"width", windowMaxHeight:"height", windowPosition:"position", backgroundOpacity:"opacity"};
  byId("language").replaceChildren(...Object.entries(languages).map(([code, name]) => new Option(name, code)));
  let config, pending = false;
  function display() {
    const s = config.settings;
    document.documentElement.dataset.theme = s.theme;
    document.documentElement.style.setProperty("--background-opacity", s.backgroundOpacity+"%");
    for (const el of fields) {
      if (el.type === "checkbox") el.checked = s[el.dataset.pref];
      else el.value = s[el.dataset.pref];
    }
    key.value = s.globalShortcut;
    mode.value = s.viewMode;
    history.checked = s.showRecent;
    clear.disabled = pending || !config.folders.some(folder => folder.lastOpenedAt);
    dialog.querySelector('[data-operation="clear_collection"]').disabled = pending || !(config.folders.length || config.categories.length);
    byId("settings").hidden = false;
  }
  async function run(command, args, message = "", restoreTab = false) {
    if (pending) return false;
    pending = true;
    for (const panel of panels) panel.inert = true;
    status.hidden = true;
    try {
      const result = await invoke(command,args);
      if (result === false) return false;
      await refresh(restoreTab);
      if (message) {status.textContent = t(message); status.hidden = false;}
      return true;
    } catch (error) {
      if (dialog.open) {status.textContent = t(error?.message) || t("Could not complete the action."); status.hidden = false;}
      else report(error);
      return false;
    } finally {
      pending = false;
      for (const panel of panels) panel.inert = false;
      if (config) display();
    }
  }
  const save = (type,value) => run("update_setting",{setting:{type,value}});
  for (const el of fields) {
    el.onchange = () => {
      if (!el.reportValidity()) return;
      const field = el.dataset.pref;
      const type = actions[field] ?? field.replace(/[A-Z]/g, c => "_"+c.toLowerCase());
      const value = el.type === "checkbox" ? el.checked : el.type === "number" ? el.valueAsNumber : el.value;
      save(type,value);
    };
  }
  mode.onchange = () => run("change_library",{change:{type:"view",mode:mode.value}});
  history.onchange = () => run("change_library",{change:{type:"history",enabled:history.checked}});
  clear.onclick = () => run("change_library",{change:{type:"clear_history"}}, t("History cleared."));
  byId("key-form").onsubmit = event => {event.preventDefault(); save("shortcut",key.value);};
  byId("default-key").onclick = () => save("shortcut","Ctrl+Alt+Space");
  for (const button of dialog.querySelectorAll("[data-operation]")) {
    const action = button.dataset.operation;
    const messages = {export:"Configuration exported.", import:"Configuration imported.", reset:"Settings reset.", clear_collection:"Collection cleared. To restore it, import the JSON file from the exports subfolder in the settings folder."};
    button.onclick = () => run("data_action",{action},messages[action],["import","reset","clear_collection"].includes(action));
  }
  function select(group) {
    for (const panel of panels) panel.hidden = panel.dataset.panel !== group;
    for (const button of groups) button.setAttribute("aria-pressed", String(button.dataset.group===group));
    status.hidden = true;
  }
  for (const button of groups) button.onclick = () => select(button.dataset.group);
  function open(group="general") {
    if (pending || !config || document.querySelector("dialog[open]")) return;
    select(group);
    dialog.showModal();
    invoke("set_editor_open", {open:true}).catch(report);
  }
  byId("settings").onclick = () => open();
  byId("shortcut-choice").onclick = () => open("keys");
  byId("close-settings").onclick = () => {if (!pending) dialog.close();};
  dialog.addEventListener("cancel", e => {if (pending) e.preventDefault();});
  dialog.addEventListener("close", () => invoke("set_editor_open", {open:!!document.querySelector("dialog[open]")}).catch(report));
  byId("enable-startup").onclick = async () => {
    if (await save("autostart",true)) byId("first-start").hidden = true;
  };
  byId("skip-startup").onclick = () => {byId("first-start").hidden = true;};
  return { open, setConfig(value) { config = value; display(); } };
}
