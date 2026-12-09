import { bindAttribute } from "./i18n.js";
// Native radio groups provide arrow-key navigation and a single Tab stop.
export function choices(root, entries, decorate) {
  let initialValue;
  for (const [value, title] of entries) {
    const label = document.createElement("label");
    const input = document.createElement("input");
    input.type = "radio";
    input.name = root.id;
    input.value = value;
    bindAttribute(input, "aria-label", title);
    bindAttribute(label, "title", title);
    label.append(input);
    decorate(label, value);
    root.append(label);
  }
  return {
    get value() { return root.querySelector(":checked")?.value ?? initialValue; },
    set value(value) {
      initialValue = value;
      for (const input of root.querySelectorAll("input")) {
        input.checked = input.value.toLowerCase() === value.toLowerCase();
      }
    }
  };
}

const colors = {
  "Yellow": "#DCB264", "Lemon": "#EBCF40", "Amber": "#CD8A24", "Orange": "#EF984B",
  "Coral": "#F07867", "Red": "#DB655F", "Burgundy": "#9E405C", "Pink": "#D97CA8",
  "Raspberry": "#C54F88", "Lilac": "#BD90D8", "Purple": "#A387D7", "Indigo": "#6366F1",
  "Blue": "#5689D3", "Light blue": "#69BACA", "Turquoise": "#36A9A3", "Mint": "#81CEB2",
  "Green": "#6CAE85", "Emerald": "#37865B", "Olive": "#929C52", "Lime": "#A3C555",
  "Sand": "#D5BE9D", "Brown": "#A47D65", "Grey": "#90949E", "Graphite": "#606674",
};

export function colorChoices(root) {
  return choices(root, Object.entries(colors).map(([name, hex]) => [hex, name]), (label, hex) => {
    label.style.backgroundColor = hex;
  });
}
