// A schematic of recorded modem traffic, not locations or ray paths.
const svg = "http://www.w3.org/2000/svg";
const nodes = [
  { x: 30, y: 38, label: "Shore" },
  { x: 104, y: 68, label: "A" },
  { x: 177, y: 60, label: "B" },
  { x: 257, y: 64, label: "C" },
];
const payload = { routine: "Survey data", order: "Shore order", ack: "Order receipt", call_fragment: "Call fragment" };

function make(tag, attrs, content) {
  const element = document.createElementNS(svg, tag);
  for (const [name, value] of Object.entries(attrs)) element.setAttribute(name, value);
  if (content) element.textContent = content;
  return element;
}

export function makeNetwork(host) {
  const graphic = make("svg", {viewBox: "0 0 290 107", "aria-hidden": "true"});
  graphic.append(make("path", {
    d: "M0 106V93L20 89L42 96L67 86L91 94L116 83L151 90L176 86L205 95L225 78L247 99L263 90L290 99V107Z",
    class: "seabed"
  }));
  const links = make("g", {class: "network-links"});
  graphic.append(links);
  for (const [index, {x, y, label}] of nodes.entries()) {
    const node = index === 0
      ? make("path", {d: `M${x} ${y-7}l7 7l-7 7l-7-7z`, class: "network-node"})
      : make("path", {d: `M${x-7} ${y}q7 -10 14 0q-7 10-14 0z`, class: "network-node"});
    graphic.append(node, make("text", {x, y: y+20}, label));
  }
  const caption = document.createElement("figcaption");
  host.append(graphic, caption);
  let prior = undefined;
  caption.textContent = "No recorded transmission yet";
  return link => {
    if (link === prior) return;
    prior = link;
    links.replaceChildren();
    if (!link) {
      caption.textContent = "No recorded transmission yet";
      return;
    }
    const source = nodes[link.from];
    const receivers = link.to.map(id => nodes[id]);
    const targets = link.available.map(id => nodes[id]);
    for (const target of targets) {
      const delivered = receivers.includes(target);
      const mid = (source.x + target.x) / 2;
      const rise = Math.min(source.y, target.y) - 8 - Math.abs(source.x - target.x) / 5;
      links.append(make("path", {
        d: `M${source.x} ${source.y}Q${mid} ${rise} ${target.x} ${target.y}`,
        "data-payload": link.payload,
        "data-delivered": delivered
      }));
      if (delivered) links.append(make("circle", {cx: target.x, cy: target.y, r: 9, class: "receiver"}));
    }
    const outcome = receivers.length ? receivers.map(node => node.label).join(", ") : "no receiver";
    const ignored = targets.filter(node => !receivers.includes(node)).map(node => node.label);
    const blocked = ignored.length ? ` (policy skips ${ignored.join(", ")})` : "";
    caption.textContent = `${payload[link.payload]}: ${source.label} → ${outcome}${blocked}`;
  };
}
