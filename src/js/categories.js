import { t } from "./i18n.js";
import { colorChoices } from "./choices.js";
import Sortable from "sortablejs";
import { createElement, GripVertical, Pencil, Trash2 } from "lucide";
import { invoke } from "@tauri-apps/api/core";

export function categoryEditor(refresh, report) {
  const dialog = document.querySelector("#category-editor");
  const list = document.querySelector("#category-list");
  const form = document.querySelector("#category-form");
  const name = document.querySelector("#category-name");
  const color = colorChoices(document.querySelector("#category-color"));
  const save = document.querySelector("#save-category");
  const cancel = document.querySelector("#cancel-edit");
  const status = document.querySelector("#editor-status");
  let categories = [], editing = null, pending = false;

  function edit(category) {
    editing = category?.id ?? null;
    name.value = category?.name ?? "";
    color.value = category?.color ?? "#6366f1";
    document.querySelector("#name-label").textContent = editing ? t("Name and colour") : t("New category");
    save.textContent = editing ? t("Save") : t("Create");
    cancel.hidden = !editing;
    name.focus();
  }

  function action(label, icon, handle) {
    const button = document.createElement("button");
    button.className = "icon-button";
    button.title = label;
    button.setAttribute("aria-label", label);
    button.append(createElement(icon, {"aria-hidden":"true"}));
    button.onclick = handle;
    return button;
  }

  async function change(command, args, message) {
    if (pending) return;
    pending = true;
    form.inert = list.inert = true;
    try {
      await invoke(command, args);
      await refresh();
      edit(null);
      status.textContent = message;
    } catch (error) {
      render();
      status.textContent = t(error?.message) ?? t("Could not save the categories.");
    } finally {
      pending = false;
      form.inert = list.inert = false;
      status.hidden = false;
    }
  }

  function render() {
    list.replaceChildren(...categories.map(c => {
      const row = document.createElement("li");
      row.dataset.id = c.id;
      const grip = createElement(GripVertical, {class: "grip", "aria-hidden":"true"});
      const dot = document.createElement("span");
      dot.className = "dot";
      dot.style.backgroundColor = c.color;
      const label = document.createElement("span");
      label.className = "category-label";
      label.textContent = c.name;
      row.append(grip, dot, label, action(t("Edit {0}", c.name), Pencil, () => edit(c)),
        action(t("Delete {0}", c.name), Trash2, () => {
          const confirm = document.createElement("button");
          confirm.textContent = t("Delete category");
          confirm.onclick = () => change("edit_category", {edit:{type:"delete",id:c.id}}, t("Category deleted. Its cards were kept."));
          const back = document.createElement("button");
          back.textContent = t("Cancel");
          back.onclick = render;
          row.replaceChildren(label, confirm, back);
          back.focus();
        }));
      return row;
    }));
  }

  Sortable.create(list, {handle: ".grip", forceFallback: true, animation: matchMedia("(prefers-reduced-motion: reduce)").matches ? 0 : 140,
    onEnd(event) {
      if (event.oldIndex === event.newIndex) return;
      const ids = Array.from(list.children, row => row.dataset.id);
      change("edit_category",{edit:{type:"reorder",ids}}, t("Order saved."));
    }
  });
  form.addEventListener("submit", event => {
    event.preventDefault();
    const fields = {name:name.value.trim(), color:color.value};
    if (!fields.name) { name.focus(); return; }
    if (editing) change("edit_category", {edit:{type:"update",id:editing,...fields}}, t("Category updated."));
    else change("create_category", fields, t("Category created."));
  });
  cancel.onclick = () => edit(null);
  document.querySelector("#close-editor").onclick = () => dialog.close();
  dialog.addEventListener("close", () => invoke("set_editor_open",{open:false}).catch(report));
  return {
    async open() {
      await invoke("set_editor_open",{open:true});
      dialog.showModal();
      status.hidden = true;
      edit(null);
    },
    setCategories(items) { categories = [...items].sort((a,b) => a.order-b.order); render(); }
  };
}
