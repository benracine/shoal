// Renderer links still navigate normally without JavaScript.
export function openingSecond(max = 3600) {
  const value = new URL(location.href).searchParams.get("t");
  return value !== null && /^\d{1,4}$/.test(value) ? Math.min(Number(value), max) : 0;
}

export function bindRendererClock(readSecond) {
  for (const link of document.querySelectorAll(".renderer-tabs a:not([aria-current])")) {
    link.addEventListener("click", async (event) => {
      if (event.defaultPrevented || event.button !== 0 ||
          event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
      event.preventDefault();
      const url = new URL(link.href);
      let timer;
      try {
        const seconds = await Promise.race([
          Promise.resolve().then(readSecond),
          new Promise(resolve => { timer = setTimeout(resolve, 350); }),
        ]);
        if (Number.isFinite(seconds)) url.searchParams.set("t", String(Math.max(0, Math.floor(seconds))));
      } catch {
        // A renderer that's unavailable must not make its neighbor unreachable.
      } finally {
        clearTimeout(timer);
      }
      location.assign(url.href);
    });
  }
}
