/**
 * ArrowLeft / ArrowRight follow the chapter page-turn links already on the
 * page. Touch gestures follow the same links on each reading surface.
 *
 * Never steal gestures that belong to the viewer or its controls.
 */
(function () {
  function isTypingTarget(el) {
    if (!el || el === document.body) {
      return false;
    }
    var tag = el.tagName;
    if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") {
      return true;
    }
    if (el.isContentEditable) {
      return true;
    }
    return false;
  }

  function isPlayerSurface(el) {
    if (!el || el === document.body || el === document.documentElement) {
      return false;
    }
    var tag = el.tagName;
    if (tag === "CANVAS" || tag === "IFRAME") {
      return true;
    }
    if (typeof el.closest === "function" && el.closest("#viewer, .controls, .replay-camera-toggle, .replay-recording-toggle, .native-camera, .native-recording, .mobile-mode, .replay-jump-menu, [role=slider], [role=tablist]")) {
      return true;
    }
    return false;
  }

  function prepareContents() {
    const picker = document.querySelector("details.contents-picker");
    if (!picker) return;
    const panel = picker.querySelector(".contents-panel");
    picker.addEventListener("toggle", () => {
      if (!picker.open) return;
      const current = panel.querySelector('[aria-current="page"]');
      if (!current) return;
      const panelTop = panel.getBoundingClientRect().top;
      const itemTop = current.getBoundingClientRect().top;
      panel.scrollTop += itemTop - panelTop - panel.clientHeight / 2 + current.clientHeight / 2;
    });
    picker.addEventListener("keydown", event => {
      if (event.key !== "Escape" || !picker.open) return;
      event.preventDefault();
      picker.open = false;
      picker.querySelector("summary").focus();
    });
  }

  prepareContents();
  const book = document.getElementById?.("mdbook-content");
  if (book) {
    const search = document.getElementById("mdbook-searchbar");
    const contents = document.getElementById("mdbook-sidebar-toggle-anchor");
    search?.addEventListener("focus", () => {
      // The phone drawer otherwise covers the search field and its results.
      if (contents?.checked && window.matchMedia("(width < 620px)").matches) contents.click();
    });
  }

  document.addEventListener("keydown", function (event) {
    if (book || event.defaultPrevented) {
      return;
    }
    if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) {
      return;
    }
    if (isTypingTarget(event.target) || isPlayerSurface(event.target) ||
        event.target?.closest?.(".contents-picker[open]")) {
      return;
    }

    var link = null;
    if (event.key === "ArrowLeft") {
      link = document.querySelector("a.chapter-prev");
    } else if (event.key === "ArrowRight") {
      link = document.querySelector("a.chapter-next");
    } else {
      return;
    }

    if (!link || !link.getAttribute("href")) {
      return;
    }
    event.preventDefault();
    window.location.assign(link.href);
  });

  // Enable on the reading surfaces, including the blank page margins.
  var chapter = document.querySelector("main.doc, main.ops-main, main.layout_main") ||
    document.querySelector("main[data-page-turn]") || book?.querySelector("main");
  if (!chapter) return;

  var start = null;
  function isChapterSurface(target) {
    return chapter.contains(target) || target === chapter.parentElement ||
      target === document.body || target === document.documentElement;
  }

  function canStart(target) {
    if (!target || typeof target.closest !== "function" ||
        isPlayerSurface(target) ||
        target.closest("nav, header, footer, button, input, textarea, select, [contenteditable], canvas, iframe, pre, table, .table-wrap")) {
      return false;
    }
    for (var el = target; el && el !== chapter; el = el.parentElement) {
      if (el.scrollWidth > el.clientWidth &&
          /^(auto|scroll)$/.test(window.getComputedStyle(el).overflowX)) {
        return false;
      }
    }
    return !window.getSelection()?.toString();
  }

  document.addEventListener("touchstart", function (event) {
    start = null;
    if (event.touches.length !== 1 || !isChapterSurface(event.target) ||
        !canStart(event.target)) return;
    var touch = event.touches[0];
    // Leave the edges to the browser's back and forward gestures.
    if (touch.clientX < 24 || touch.clientX > window.innerWidth - 24) return;
    start = { id: touch.identifier, x: touch.clientX, y: touch.clientY };
  }, { passive: true });

  document.addEventListener("touchmove", function (event) {
    if (!start) return;
    var touch = event.touches[0];
    if (event.touches.length !== 1 || touch.identifier !== start.id ||
        Math.abs(touch.clientY - start.y) > 48) start = null;
  }, { passive: true });

  document.addEventListener("touchcancel", function () {
    start = null;
  }, { passive: true });

  document.addEventListener("touchend", function (event) {
    var gesture = start;
    start = null;
    if (!gesture || event.touches.length || window.getSelection()?.toString()) return;
    var touch = event.changedTouches[0];
    if (!touch || touch.identifier !== gesture.id) return;
    var dx = touch.clientX - gesture.x;
    var dy = touch.clientY - gesture.y;
    if (Math.abs(dx) < 72 || Math.abs(dy) > 48 || Math.abs(dx) < 1.7 * Math.abs(dy)) return;
    var link = document.querySelector(dx < 0 ? "a.chapter-next" : "a.chapter-prev") ||
      (book && document.querySelector(dx < 0 ? "a.nav-chapters.next" : "a.nav-chapters.previous"));
    if (link && link.getAttribute("href")) {
      if (event.cancelable) event.preventDefault();
      window.location.assign(link.href);
    }
  }, { passive: false });
})();
