import messages from "../locales.json";

export const languages = {
  en: "English", cmn: "普通话", hi: "हिन्दी", es: "Español", ar: "العربية الفصحى",
  fr: "Français", bn: "বাংলা", pt: "Português", id: "Bahasa Indonesia", ur: "اردو",
  ru: "Русский", de: "Deutsch", ja: "日本語", pcm: "Naijá", arz: "مصرى",
};

let language = "en";
const bindings = [];
export function t(source, ...values) {
  const entries = messages[language];
  const text = Object.hasOwn(entries, source) ? entries[source] : source;
  return values.length ? text.replace(/\{(\d+)\}/g, (key, n) => values[n] ?? key) : text;
}

export function bindAttribute(element, attribute, source) {
  const update = () => element.setAttribute(attribute, t(source));
  bindings.push(update);
  update();
}

// Capture the original markup before the first render. User data is never scanned.
export function bindMarkup(root) {
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  while (walker.nextNode()) {
    const node = walker.currentNode;
    const original = node.data;
    const source = original.trim();
    if (Object.hasOwn(messages.ru, source)) {
      bindings.push(() => { node.data = original.replace(source, () => t(source)); });
    }
  }
  for (const element of root.querySelectorAll("[aria-label], [title], [placeholder]")) {
    for (const attr of ["aria-label", "title", "placeholder"]) {
      const source = element.getAttribute(attr);
      if (source && Object.hasOwn(messages.ru, source)) bindAttribute(element, attr, source);
    }
  }
}

export function setLanguage(code) {
  if (!Object.hasOwn(languages, code) || code === language) return;
  language = code;
  document.documentElement.lang = code === "cmn" ? "zh-Hans" : code;
  document.documentElement.dir = ["ar", "arz", "ur"].includes(code) ? "rtl" : "ltr";
  for (const update of bindings) update();
}
