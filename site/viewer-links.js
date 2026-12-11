// Renderer links still navigate normally without JavaScript.
export function openingSecond(max = 3600) {
  const value = new URL(location.href).searchParams.get("t");
  return value !== null && /^\d{1,4}$/.test(value) ? Math.min(Number(value), max) : 0;
}

export function bindRendererClock(readSecond, fallback = openingSecond) {
  for (const link of document.querySelectorAll(".renderer-tabs a:not([aria-current])")) {
    link.addEventListener("click", async (event) => {
      if (event.defaultPrevented || event.button !== 0 ||
          event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
      event.preventDefault();
      const url = new URL(link.href);
      let timer;
      let seconds = fallback();
      try {
        const current = await Promise.race([
          Promise.resolve().then(readSecond),
          new Promise(resolve => { timer = setTimeout(resolve, 850); }),
        ]);
        if (Number.isFinite(current)) seconds = current;
      } catch {
        // A renderer that's unavailable must not make its neighbor unreachable.
      } finally {
        clearTimeout(timer);
      }
      if (Number.isFinite(seconds)) url.searchParams.set("t", String(Math.max(0, Math.floor(seconds))));
      location.assign(url.href);
    });
  }
}
